use crate::{
    error::AppError,
    models::{BalanceSnapshot, Transaction},
};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub struct LedgerService {
    pool: PgPool,
}

impl LedgerService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn record_transfer(
        &self,
        from_wallet_id: Uuid,
        to_wallet_id: Uuid,
        amount: f64,
        currency: &str,
    ) -> Result<Transaction, AppError> {
        let mut tx = self.pool.begin().await.map_err(AppError::Database)?;

        // Create transaction record
        let transaction = Transaction::new(
            from_wallet_id,
            to_wallet_id,
            amount,
            currency.to_string(),
            "TRANSFER".to_string(),
        );

        sqlx::query_as!(
            Transaction,
            r#"
            INSERT INTO transactions 
            (id, from_wallet_id, to_wallet_id, amount, currency, transaction_type, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#,
            transaction.id,
            transaction.from_wallet_id,
            transaction.to_wallet_id,
            transaction.amount,
            transaction.currency,
            transaction.transaction_type,
            transaction.status,
            transaction.created_at,
            transaction.updated_at,
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        // Update wallet balances
        sqlx::query!(
            "UPDATE wallets SET balance = balance - $1 WHERE id = $2",
            amount,
            from_wallet_id
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        sqlx::query!(
            "UPDATE wallets SET balance = balance + $1 WHERE id = $2",
            amount,
            to_wallet_id
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        tx.commit().await.map_err(AppError::Database)?;

        Ok(transaction)
    }

    pub async fn create_snapshot(&self, wallet_id: Uuid) -> Result<BalanceSnapshot, AppError> {
        let balance = sqlx::query!("SELECT balance FROM wallets WHERE id = $1", wallet_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => AppError::NotFound("Wallet not found".into()),
                e => AppError::Database(e),
            })?
            .balance;

        let snapshot = BalanceSnapshot::new(wallet_id, balance);

        sqlx::query!(
            r#"
            INSERT INTO balance_snapshots (id, wallet_id, balance, snapshot_time, reconciled)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
            snapshot.id,
            snapshot.wallet_id,
            snapshot.balance,
            snapshot.snapshot_time,
            snapshot.reconciled,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::Database)?;

        Ok(snapshot)
    }

    pub async fn reconcile_balance(&self, wallet_id: Uuid) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await.map_err(AppError::Database)?;

        // Get current balance
        let wallet_balance = sqlx::query!("SELECT balance FROM wallets WHERE id = $1", wallet_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(AppError::Database)?
            .balance;

        // Calculate expected balance from transactions
        let transaction_balance: f64 = sqlx::query!(
            r#"
            SELECT 
                COALESCE(SUM(CASE 
                    WHEN to_wallet_id = $1 THEN amount 
                    WHEN from_wallet_id = $1 THEN -amount 
                    ELSE 0 
                END), 0) as balance
            FROM transactions 
            WHERE (from_wallet_id = $1 OR to_wallet_id = $1)
                AND status = 'COMPLETED'
            "#,
            wallet_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(AppError::Database)?
        .balance;

        // Create snapshot
        let snapshot = BalanceSnapshot {
            id: Uuid::new_v4(),
            wallet_id,
            balance: wallet_balance,
            snapshot_time: Utc::now(),
            reconciled: wallet_balance == transaction_balance,
        };

        sqlx::query!(
            r#"
            INSERT INTO balance_snapshots (id, wallet_id, balance, snapshot_time, reconciled)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            snapshot.id,
            snapshot.wallet_id,
            snapshot.balance,
            snapshot.snapshot_time,
            snapshot.reconciled,
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        // If balances don't match, log discrepancy
        if !snapshot.reconciled {
            sqlx::query!(
                r#"
                INSERT INTO audit_logs (
                    id, user_id, action, entity_type, entity_id, 
                    old_value, new_value, created_at
                )
                VALUES (
                    $1, $2, 'RECONCILIATION_FAILED', 'WALLET', $3,
                    $4, $5, $6
                )
                "#,
                Uuid::new_v4(),
                None::<Uuid>, // System action
                wallet_id,
                serde_json::json!({ "wallet_balance": wallet_balance }),
                serde_json::json!({ "transaction_balance": transaction_balance }),
                Utc::now(),
            )
            .execute(&mut *tx)
            .await
            .map_err(AppError::Database)?;
        }

        tx.commit().await.map_err(AppError::Database)?;
        Ok(())
    }
}

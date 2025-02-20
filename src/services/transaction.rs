use crate::{
    error::AppError,
    models::{Transaction, TransactionStatusHistory},
    schema::request::CreateTransactionRequest,
};
use sqlx::PgPool;
use uuid::Uuid;

pub struct TransactionService {
    pool: PgPool,
}

impl TransactionService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_transaction(
        &self,
        request: CreateTransactionRequest,
    ) -> Result<Transaction, AppError> {
        let mut tx = self.pool.begin().await.map_err(AppError::Database)?;

        // Check if sender has sufficient balance
        let sender_balance = sqlx::query!(
            "SELECT balance FROM wallets WHERE id = $1 FOR UPDATE",
            Uuid::parse_str(&request.from_wallet_id.to_string())
                .map_err(|_| AppError::Validation("Invalid sender wallet ID".into()))?
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Sender wallet not found".into()),
            e => AppError::Database(e),
        })?
        .balance;

        if sender_balance < request.amount {
            return Err(AppError::InsufficientFunds);
        }

        // Create transaction
        let transaction = Transaction::new(
            Some(
                Uuid::parse_str(&request.from_wallet_id.to_string())
                    .map_err(|_| AppError::Validation("Invalid sender wallet ID".into()))?,
            ),
            Some(
                Uuid::parse_str(&request.to_wallet_id.to_string())
                    .map_err(|_| AppError::Validation("Invalid recipient wallet ID".into()))?,
            ),
            request.amount,
            request.currency,
            "TRANSFER".to_string(),
        );

        // Create transaction record
        let transaction = sqlx::query_as!(
            Transaction,
            r#"
        INSERT INTO transactions
        ( from_wallet_id, to_wallet_id, amount, currency, transaction_type)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#,
            transaction.from_wallet_id,
            transaction.to_wallet_id,
            transaction.amount,
            transaction.currency,
            transaction.transaction_type,
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        // Create transaction status history
        let status_history = TransactionStatusHistory::new(
            transaction.id,
            "PENDING".to_string(),
            Some("Transaction initiated".to_string()),
        );

        sqlx::query!(
            r#"
            INSERT INTO transaction_status_history (id, transaction_id, status, notes, created_at)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            status_history.id,
            status_history.transaction_id,
            status_history.status,
            status_history.notes,
            status_history.created_at,
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        // Update balances
        sqlx::query!(
            "UPDATE wallets SET balance = balance - $1 WHERE id = $2",
            request.amount,
            transaction.from_wallet_id
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        sqlx::query!(
            "UPDATE wallets SET balance = balance + $1 WHERE id = $2",
            request.amount,
            transaction.to_wallet_id
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        tx.commit().await.map_err(AppError::Database)?;

        Ok(transaction)
    }

    pub async fn get_wallet_transactions(
        &self,
        wallet_id: Uuid,
    ) -> Result<Vec<Transaction>, AppError> {
        let transactions = sqlx::query_as!(
            Transaction,
            r#"
            SELECT * FROM transactions
            WHERE from_wallet_id = $1 OR to_wallet_id = $1
            ORDER BY created_at DESC
            "#,
            wallet_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::Database)?;

        Ok(transactions)
    }
}

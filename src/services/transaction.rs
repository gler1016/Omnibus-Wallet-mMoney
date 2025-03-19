use crate::{
    error::AppError,
    models::{Transaction, TransactionStatusHistory},
    schema::request::CreateTransactionRequest,
};
use sqlx::PgPool;
use uuid::Uuid;

/// Service for transaction operations
pub struct TransactionService {
    /// Database connection pool
    pool: PgPool,
}

impl TransactionService {
    /// Creates a new TransactionService
    ///
    /// # Arguments
    /// * `pool` - PostgreSQL connection pool
    ///
    /// # Returns
    /// * `Self` - New TransactionService instance
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Creates a new transaction between wallets
    ///
    /// Performs balance checks, updates wallet balances, and creates transaction records
    /// All operations are executed in a database transaction for atomicity
    ///
    /// # Arguments
    /// * `request` - Transaction creation request containing source wallet, destination wallet, amount, and currency
    ///
    /// # Returns
    /// * `Result<Transaction, AppError>` - Created transaction or error
    pub async fn create_transaction(
        &self,
        request: CreateTransactionRequest,
    ) -> Result<Transaction, AppError> {
        // Begin database transaction
        let mut tx = self.pool.begin().await.map_err(AppError::Database)?;

        // Parse sender wallet UUID
        let from_wallet_id = Uuid::parse_str(&request.from_wallet_id.to_string())
            .map_err(|_| AppError::Validation("Invalid sender wallet ID".into()))?;

        // Check if sender has sufficient balance (with FOR UPDATE to lock the row)
        let sender_balance = sqlx::query!(
            "SELECT balance FROM wallets WHERE id = $1 FOR UPDATE",
            from_wallet_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Sender wallet not found".into()),
            e => AppError::Database(e),
        })?
        .balance;

        // Validate sufficient funds
        if sender_balance < request.amount {
            return Err(AppError::InsufficientFunds);
        }

        // Parse recipient wallet UUID
        let to_wallet_id = Uuid::parse_str(&request.to_wallet_id.to_string())
            .map_err(|_| AppError::Validation("Invalid recipient wallet ID".into()))?;

        // Create transaction object
        let transaction = Transaction::new(
            Some(from_wallet_id),
            Some(to_wallet_id),
            request.amount,
            request.currency,
            "TRANSFER".to_string(),
        );

        // Insert transaction into database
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

        // Create transaction status history record
        let status_history = TransactionStatusHistory::new(
            transaction.id,
            "PENDING".to_string(),
            Some("Transaction initiated".to_string()),
        );

        // Insert status history into database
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

        // Update sender wallet balance (subtract amount)
        sqlx::query!(
            "UPDATE wallets SET balance = balance - $1 WHERE id = $2",
            request.amount,
            transaction.from_wallet_id
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        // Update recipient wallet balance (add amount)
        sqlx::query!(
            "UPDATE wallets SET balance = balance + $1 WHERE id = $2",
            request.amount,
            transaction.to_wallet_id
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        // Commit the transaction
        tx.commit().await.map_err(AppError::Database)?;

        Ok(transaction)
    }

    /// Retrieves all transactions for a specific wallet
    ///
    /// Includes both incoming and outgoing transactions
    ///
    /// # Arguments
    /// * `wallet_id` - Wallet UUID to get transactions for
    ///
    /// # Returns
    /// * `Result<Vec<Transaction>, AppError>` - List of transactions or error
    pub async fn get_wallet_transactions(
        &self,
        wallet_id: Uuid,
    ) -> Result<Vec<Transaction>, AppError> {
        // Query transactions where the wallet is either sender or recipient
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

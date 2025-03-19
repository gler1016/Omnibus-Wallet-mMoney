use crate::{error::AppError, models::User, schema::request::CreateTransactionRequest};
use sqlx::PgPool;
use uuid::Uuid;

/// Service for user operations
pub struct UserService {
    /// Database connection pool
    pool: PgPool,
}

impl UserService {
    /// Creates a new UserService
    ///
    /// # Arguments
    /// * `pool` - PostgreSQL connection pool
    ///
    /// # Returns
    /// * `Self` - New UserService instance
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Creates a new user or returns existing user with given ID
    ///
    /// # Arguments
    /// * `user_id` - External user identifier (mmoney_id)
    ///
    /// # Returns
    /// * `Result<User, AppError>` - Created/existing user or error
    pub async fn create_user(&self, user_id: String) -> Result<User, AppError> {
        // Create User object with provided ID
        let user = User::new(user_id);

        // Begin database transaction
        let mut tx = self.pool.begin().await.map_err(AppError::Database)?;

        // Try to insert user with ON CONFLICT DO NOTHING to handle existing users
        let row = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (id, mmoney_id, created_at, updated_at)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (mmoney_id) DO NOTHING
            RETURNING *
            "#,
            user.id,
            user.mmoney_id,
            user.created_at,
            user.updated_at,
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        // If insert returned no row (conflict), fetch existing user
        let user = match row {
            Some(row) => row,
            None => sqlx::query_as!(
                User,
                "SELECT * FROM users WHERE mmoney_id = $1",
                user.mmoney_id
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(AppError::Database)?,
        };

        // Commit the transaction
        tx.commit().await.map_err(AppError::Database)?;
        Ok(user)
    }

    // Commented out unimplemented method
    // /// Retrieves user transactions
    // ///
    // /// # Arguments
    // /// * `wallet_id` - Wallet UUID to get transactions for
    // ///
    // /// # Returns
    // /// * `Result<Vec<Transaction>, AppError>` - List of transactions or error
    // pub async fn get_user(
    //     &self,
    //     wallet_id: Uuid,
    // ) -> Result<Vec<Transaction>, AppError> {
    //     let transactions = sqlx::query_as!(
    //         Transaction,
    //         r#"
    //         SELECT * FROM transactions
    //         WHERE from_wallet_id = $1 OR to_wallet_id = $1
    //         ORDER BY created_at DESC
    //         "#,
    //         wallet_id
    //     )
    //     .fetch_all(&self.pool)
    //     .await
    //     .map_err(AppError::Database)?;

    //     Ok(transactions)
    // }
}

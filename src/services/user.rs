use crate::{error::AppError, models::User, schema::request::CreateTransactionRequest};
use sqlx::PgPool;
use uuid::Uuid;

pub struct UserService {
    pool: PgPool,
}

impl UserService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_user(&self, user_id: String) -> Result<User, AppError> {
        let user = User::new(user_id);

        let mut tx = self.pool.begin().await.map_err(AppError::Database)?;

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

        tx.commit().await.map_err(AppError::Database)?;
        Ok(user)
    }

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

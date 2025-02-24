use crate::{
    error::AppError,
    models::{BlockchainWallet, User, Wallet, WalletType},
    schema::request::{CreateUserWalletRequest, CreateWalletRequest, UpdateUserBalanceRequest},
    utils::blockchain::generate_keypair,
};
use sqlx::PgPool;
use uuid::Uuid;
pub struct WalletService {
    pool: PgPool,
}

impl WalletService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_wallet(&self, request: CreateWalletRequest) -> Result<Wallet, AppError> {
        let wallet = Wallet::new(request.user_id, request.currency, request.wallet_type);

        let wallet = sqlx::query_as!(
            Wallet,
            r#"
            INSERT INTO wallets (id, user_id, currency, balance, frozen_balance, wallet_type, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
            wallet.id,
            wallet.user_id,
            wallet.currency,
            wallet.balance,
            wallet.frozen_balance,
            wallet.wallet_type,
            wallet.created_at,
            wallet.updated_at,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::Database)?;

        Ok(wallet)
    }

    pub async fn create_user_wallet(
        &self,
        user: User,
        request: CreateUserWalletRequest,
    ) -> Result<BlockchainWallet, AppError> {
        let mut tx: sqlx::Transaction<'_, sqlx::Postgres> =
            self.pool.begin().await.map_err(AppError::Database)?;

        let wallet = Wallet::new(
            user.mmoney_id,
            request.currency,
            String::from(WalletType::USER.as_str()),
        );

        let wallet = sqlx::query_as!(
            Wallet,
            r#"
            INSERT INTO wallets (id, user_id, currency, balance, frozen_balance, wallet_type, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
            wallet.id,
            wallet.user_id,
            wallet.currency,
            wallet.balance,
            wallet.frozen_balance,
            wallet.wallet_type,
            wallet.created_at,
            wallet.updated_at,
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        let address = generate_keypair(user.account_id, 0)
            .map_err(|e| AppError::Blockchain(e.to_string()))?;

        // TODO: Encrypt private key before storing

        let blockchain_wallet =
            BlockchainWallet::new(wallet.id, String::from("SOLANA"), address, None, 1);

        let blockchain_wallet = sqlx::query_as!(
        BlockchainWallet,
        r#"
        INSERT INTO blockchain_wallets (id, omnibus_wallet_id, blockchain, public_key, private_key_encrypted, key_index, reconciled_signature, is_active, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *
        "#,
        blockchain_wallet.id,
        blockchain_wallet.omnibus_wallet_id,
        blockchain_wallet.blockchain,
        blockchain_wallet.public_key,
        blockchain_wallet.private_key_encrypted,
        blockchain_wallet.key_index,
        blockchain_wallet.reconciled_signature,
        blockchain_wallet.is_active,
        blockchain_wallet.created_at,
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(AppError::Database)?;

        tx.commit().await.map_err(AppError::Database)?;

        Ok(blockchain_wallet)

        // Ok(wallet)
    }

    pub async fn get_user_wallets(&self, user_id: String) -> Result<Vec<Wallet>, AppError> {
        let wallets = sqlx::query_as!(Wallet, "SELECT * FROM wallets WHERE user_id = $1", user_id)
            .fetch_all(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(wallets)
    }

    pub async fn get_wallet(&self, wallet_id: Uuid) -> Result<Wallet, AppError> {
        let wallet = sqlx::query_as!(Wallet, "SELECT * FROM wallets WHERE id = $1", wallet_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => AppError::NotFound("Wallet not found".into()),
                e => AppError::Database(e),
            })?;

        Ok(wallet)
    }

    pub async fn list_wallets(&self) -> Result<Vec<Wallet>, AppError> {
        let wallets = sqlx::query_as!(Wallet, "SELECT * FROM wallets")
            .fetch_all(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(wallets)
    }

    pub async fn update_user_balance(
        &self,
        user_id: String,
        balance_update: UpdateUserBalanceRequest,
    ) -> Result<Wallet, AppError> {
        let wallet_update = sqlx::query_as!(
            Wallet,
            "UPDATE wallets SET balance = balance + $1 WHERE user_id = $2 AND currency = $3 RETURNING *",
            balance_update.amount,
            user_id,
            balance_update.currency
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::Database)?;

        Ok(wallet_update)
    }

    pub async fn delete_wallet(&self, wallet_id: Uuid) -> Result<&str, AppError> {
        let rows_affected = sqlx::query!("DELETE FROM wallets WHERE id = $1", wallet_id)
            .execute(&self.pool)
            .await?
            .rows_affected();

        if rows_affected == 0 {
            return Err(AppError::NotFound(format!(
                "Wallet with ID: {} not found",
                wallet_id
            )));
        }

        Ok("Wallet deleted succesfully.")
    }

    pub async fn get_user_blockchain_wallet(
        &self,
        user_id: &str,
        currency: &str,
    ) -> Result<BlockchainWallet, AppError> {
        let wallet = sqlx::query_as!(
            BlockchainWallet,
            r#"
            SELECT bw.* 
            FROM blockchain_wallets bw
            JOIN wallets w ON w.id = bw.omnibus_wallet_id
            WHERE w.user_id = $1 AND w.currency = $2
            "#,
            user_id.to_string(),
            currency.to_uppercase(),
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Blockchain wallet not found".into()),
            _ => AppError::Database(e),
        })?;

        Ok(wallet)
    }

    pub async fn get_blockchain_wallet(&self, id: Uuid) -> Result<BlockchainWallet, AppError> {
        let wallet = sqlx::query_as!(
            BlockchainWallet,
            "SELECT * FROM blockchain_wallets WHERE id = $1",
            id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Blockchain Wallet not found".into()),
            e => AppError::Database(e),
        })?;

        Ok(wallet)
    }

    pub async fn list_blockchain_wallets(&self) -> Result<Vec<BlockchainWallet>, AppError> {
        let wallets = sqlx::query_as!(BlockchainWallet, "SELECT * FROM blockchain_wallets")
            .fetch_all(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(wallets)
    }

    pub async fn delete_blockchain_wallet(&self, id: Uuid) -> Result<&str, AppError> {
        let rows_affected = sqlx::query!("DELETE FROM blockchain_wallets WHERE id = $1", id)
            .execute(&self.pool)
            .await?
            .rows_affected();

        if rows_affected == 0 {
            return Err(AppError::NotFound(format!(
                "Blockchain Wallet with ID: {} not found",
                id
            )));
        }

        Ok("Blockchain Wallet deleted succesfully.")
    }
}

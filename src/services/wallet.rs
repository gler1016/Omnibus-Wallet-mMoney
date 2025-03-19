use crate::{
    error::AppError,
    models::{BlockchainWallet, User, Wallet, WalletType},
    schema::request::{CreateUserWalletRequest, CreateWalletRequest, UpdateUserBalanceRequest},
};
use reqwest::Client;
use reqwest::Error as ReqwestError;
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_derivation_path::DerivationPath;
use solana_sdk::pubkey::Pubkey;
use sqlx::PgPool;
use std::str::FromStr;
use thiserror::Error;
use uuid::Uuid;

/// Custom error type for key generation operations
#[derive(Error, Debug)]
pub enum KeygenError {
    /// Error in Solana derivation path format
    #[error("Invalid derivation path: {0}")]
    DerivationPath(#[from] solana_derivation_path::DerivationPathError),

    /// HTTP request error when calling KMS
    #[error("Reqwest error: {0}")]
    ReqwestError(#[from] reqwest::Error),

    /// Validation error during key generation
    #[error("Validation error: {0}")]
    KeypairGeneration(String),

    /// Error parsing KMS response
    #[error("Parse Error: {0}")]
    ResponseParse(String),
}

/// Request structure for key derivation API
#[derive(Serialize)]
struct DeriveRequest {
    /// BIP-44 derivation path
    path: String,
}

/// Response structure from key derivation API
#[derive(Deserialize)]
struct DeriveAddressResponse {
    /// Success flag
    success: bool,

    /// Response data containing address
    data: KmsData,

    /// Optional error message
    error: Option<String>,
}

/// Data structure in key derivation API response
#[derive(Deserialize)]
struct KmsData {
    /// Derived wallet address
    address: String,
}

/// Service for wallet operations
pub struct WalletService {
    /// Database connection pool
    pool: PgPool,

    /// URL for Key Management Service
    kms_url: String,
}

impl WalletService {
    /// Creates a new WalletService
    ///
    /// # Arguments
    /// * `pool` - PostgreSQL connection pool
    /// * `kms_url` - URL of the Key Management Service
    ///
    /// # Returns
    /// * `Self` - New WalletService instance
    pub fn new(pool: PgPool, kms_url: &str) -> Self {
        Self {
            pool,
            kms_url: kms_url.to_string(),
        }
    }

    /// Creates a new wallet
    ///
    /// # Arguments
    /// * `request` - Wallet creation request data
    ///
    /// # Returns
    /// * `Result<Wallet, AppError>` - Created wallet or error
    pub async fn create_wallet(&self, request: CreateWalletRequest) -> Result<Wallet, AppError> {
        // Create new wallet object
        let wallet = Wallet::new(request.user_id, request.currency, request.wallet_type);

        // Insert wallet into database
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

    /// Creates a wallet with associated blockchain wallet for a user
    ///
    /// # Arguments
    /// * `user` - User to create wallet for
    /// * `request` - Wallet creation request data
    ///
    /// # Returns
    /// * `Result<BlockchainWallet, AppError>` - Created blockchain wallet or error
    pub async fn create_user_wallet(
        &self,
        user: User,
        request: CreateUserWalletRequest,
    ) -> Result<BlockchainWallet, AppError> {
        // Begin database transaction
        let mut tx: sqlx::Transaction<'_, sqlx::Postgres> =
            self.pool.begin().await.map_err(AppError::Database)?;

        // Create virtual wallet
        let wallet = Wallet::new(
            user.mmoney_id,
            request.currency,
            String::from(WalletType::USER.as_str()),
        );

        // Insert wallet into database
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

        // Generate blockchain address using KMS
        let address = Self::generate_address(&self, user.account_id, 0)
            .await
            .map_err(|e| AppError::Blockchain(e.to_string()))?;

        // TODO: Encrypt private key before storing

        // Create blockchain wallet
        let blockchain_wallet =
            BlockchainWallet::new(wallet.id, String::from("SOLANA"), address, None, 1);

        // Insert blockchain wallet into database
        let blockchain_wallet = sqlx::query_as!(
        BlockchainWallet,
        r#"
        INSERT INTO blockchain_wallets (id, omnibus_wallet_id, blockchain, public_key, private_key_encrypted, key_index, token_account_last_signatures, is_active, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *
        "#,
        blockchain_wallet.id,
        blockchain_wallet.omnibus_wallet_id,
        blockchain_wallet.blockchain,
        blockchain_wallet.public_key,
        blockchain_wallet.private_key_encrypted,
        blockchain_wallet.key_index,
        blockchain_wallet.token_account_last_signatures,
        blockchain_wallet.is_active,
        blockchain_wallet.created_at,
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(AppError::Database)?;

        // Commit the transaction
        tx.commit().await.map_err(AppError::Database)?;

        Ok(blockchain_wallet)
    }

    /// Retrieves all wallets for a specific user
    ///
    /// # Arguments
    /// * `user_id` - User ID to get wallets for
    ///
    /// # Returns
    /// * `Result<Vec<Wallet>, AppError>` - List of user's wallets or error
    pub async fn get_user_wallets(&self, user_id: String) -> Result<Vec<Wallet>, AppError> {
        // Query all wallets for the user
        let wallets = sqlx::query_as!(Wallet, "SELECT * FROM wallets WHERE user_id = $1", user_id)
            .fetch_all(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(wallets)
    }

    /// Retrieves a specific wallet by ID
    ///
    /// # Arguments
    /// * `wallet_id` - Wallet UUID to retrieve
    ///
    /// # Returns
    /// * `Result<Wallet, AppError>` - Wallet or error
    pub async fn get_wallet(&self, wallet_id: Uuid) -> Result<Wallet, AppError> {
        // Query wallet by ID
        let wallet = sqlx::query_as!(Wallet, "SELECT * FROM wallets WHERE id = $1", wallet_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => AppError::NotFound("Wallet not found".into()),
                e => AppError::Database(e),
            })?;

        Ok(wallet)
    }

    /// Retrieves all wallets
    ///
    /// # Returns
    /// * `Result<Vec<Wallet>, AppError>` - List of all wallets or error
    pub async fn list_wallets(&self) -> Result<Vec<Wallet>, AppError> {
        // Query all wallets
        let wallets = sqlx::query_as!(Wallet, "SELECT * FROM wallets")
            .fetch_all(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(wallets)
    }

    /// Updates a user's wallet balance
    ///
    /// # Arguments
    /// * `user_id` - User ID to update balance for
    /// * `balance_update` - Balance update request containing amount and currency
    ///
    /// # Returns
    /// * `Result<Wallet, AppError>` - Updated wallet or error
    pub async fn update_user_balance(
        &self,
        user_id: String,
        balance_update: UpdateUserBalanceRequest,
    ) -> Result<Wallet, AppError> {
        // Update wallet balance and return updated wallet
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

    /// Deletes a wallet
    ///
    /// # Arguments
    /// * `wallet_id` - Wallet UUID to delete
    ///
    /// # Returns
    /// * `Result<&str, AppError>` - Success message or error
    pub async fn delete_wallet(&self, wallet_id: Uuid) -> Result<&str, AppError> {
        // Delete wallet by ID
        let rows_affected = sqlx::query!("DELETE FROM wallets WHERE id = $1", wallet_id)
            .execute(&self.pool)
            .await?
            .rows_affected();

        // Check if wallet was found and deleted
        if rows_affected == 0 {
            return Err(AppError::NotFound(format!(
                "Wallet with ID: {} not found",
                wallet_id
            )));
        }

        Ok("Wallet deleted succesfully.")
    }

    /// Retrieves a user's blockchain wallet for a specific currency
    ///
    /// # Arguments
    /// * `user_id` - User ID to get blockchain wallet for
    /// * `currency` - Currency code (e.g., "SOL")
    ///
    /// # Returns
    /// * `Result<BlockchainWallet, AppError>` - User's blockchain wallet or error
    pub async fn get_user_blockchain_wallet(
        &self,
        user_id: &str,
        currency: &str,
    ) -> Result<BlockchainWallet, AppError> {
        // Query blockchain wallet by joining with virtual wallet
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

    /// Retrieves a blockchain wallet by ID
    ///
    /// # Arguments
    /// * `id` - Blockchain wallet UUID
    ///
    /// # Returns
    /// * `Result<BlockchainWallet, AppError>` - Blockchain wallet or error
    pub async fn get_blockchain_wallet(&self, id: Uuid) -> Result<BlockchainWallet, AppError> {
        // Query blockchain wallet by ID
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

    /// Retrieves all blockchain wallets
    ///
    /// # Returns
    /// * `Result<Vec<BlockchainWallet>, AppError>` - List of all blockchain wallets or error
    pub async fn list_blockchain_wallets(&self) -> Result<Vec<BlockchainWallet>, AppError> {
        // Query all blockchain wallets
        let wallets = sqlx::query_as!(BlockchainWallet, "SELECT * FROM blockchain_wallets")
            .fetch_all(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(wallets)
    }

    /// Deletes a blockchain wallet
    ///
    /// # Arguments
    /// * `id` - Blockchain wallet UUID to delete
    ///
    /// # Returns
    /// * `Result<&str, AppError>` - Success message or error
    pub async fn delete_blockchain_wallet(&self, id: Uuid) -> Result<&str, AppError> {
        // Delete blockchain wallet by ID
        let rows_affected = sqlx::query!("DELETE FROM blockchain_wallets WHERE id = $1", id)
            .execute(&self.pool)
            .await?
            .rows_affected();

        // Check if wallet was found and deleted
        if rows_affected == 0 {
            return Err(AppError::NotFound(format!(
                "Blockchain Wallet with ID: {} not found",
                id
            )));
        }

        Ok("Blockchain Wallet deleted succesfully.")
    }

    /// Generates a blockchain address using the external KMS service
    ///
    /// Uses BIP-44 derivation path for Solana
    ///
    /// # Arguments
    /// * `account` - Account index for derivation path
    /// * `index` - Address index for derivation path
    ///
    /// # Returns
    /// * `Result<String, KeygenError>` - Generated address or error
    pub async fn generate_address(&self, account: i32, index: u32) -> Result<String, KeygenError> {
        // Solana BIP-44 path: m/44'/501'/account_index'/0'
        let derivation_path = format!("m/44'/501'/{}'/0'/{}'", account, index);

        println!("Using derivation path: {}", derivation_path);

        // Create the request payload
        let request = DeriveRequest {
            path: derivation_path,
        };

        // Make the HTTP request to the derivation service
        let client = Client::new();
        let response = client
            .post(format!("{}/derive-address", &self.kms_url))
            .json(&request)
            .send()
            .await?;

        // Parse the response
        if response.status().is_success() {
            println!("{:?}", response);
            let derive_response = response
                .json::<DeriveAddressResponse>()
                .await
                .map_err(|e| KeygenError::ResponseParse(e.to_string()))?;

            // Return the base58-encoded Solana public key
            Ok(derive_response.data.address)
        } else {
            Err(KeygenError::KeypairGeneration(format!(
                "Service returned error status: {}",
                response.status()
            )))
        }
    }
}

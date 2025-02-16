use crate::error::AppError;
use crate::models::BlockchainWallet;
use bip32::{DerivationPath, Mnemonic, XPrv};
use bip39::{Language, Seed};
use sha2::Sha512;
use uuid::Uuid;

pub struct KeyManagementService {
    encryption_service: Arc<EncryptionService>,
    pool: PgPool,
    master_seed: Option<Seed>,
}

impl KeyManagementService {
    pub fn new(encryption_service: Arc<EncryptionService>, pool: PgPool) -> Self {
        Self {
            encryption_service,
            pool,
            master_seed: None,
        }
    }

    pub fn initialize_master_seed(
        &mut self,
        mnemonic_phrase: Option<String>,
    ) -> Result<String, AppError> {
        let mnemonic = match mnemonic_phrase {
            Some(phrase) => Mnemonic::parse(&phrase)
                .map_err(|e| AppError::Validation(format!("Invalid mnemonic: {}", e)))?,
            None => Mnemonic::generate(12)
                .map_err(|e| AppError::Auth(format!("Failed to generate mnemonic: {}", e)))?,
        };

        let seed = Seed::new(&mnemonic, "");
        self.master_seed = Some(seed);

        Ok(mnemonic.to_string())
    }

    pub async fn derive_wallet_address(
        &self,
        blockchain: &str,
        index: u32,
        omnibus_wallet_id: Uuid,
    ) -> Result<BlockchainWallet, AppError> {
        let seed = self
            .master_seed
            .as_ref()
            .ok_or_else(|| AppError::Auth("Master seed not initialized".into()))?;

        // Derive path based on blockchain and index
        let path = match blockchain {
            "SOLANA" => format!("m/44'/501'/0'/0/{}", index), // Solana's BIP44
            "ETHEREUM" => format!("m/44'/60'/0'/0/{}", index), // Ethereum's BIP44
            _ => return Err(AppError::Validation("Unsupported blockchain".into())),
        };

        let path = DerivationPath::from_str(&path)
            .map_err(|e| AppError::Validation(format!("Invalid derivation path: {}", e)))?;

        let master_key = XPrv::derive_from_path(seed.as_bytes(), &path, Sha512::default())
            .map_err(|e| AppError::Auth(format!("Key derivation failed: {}", e)))?;

        let private_key = master_key.private_key();
        let public_key = master_key.public_key();

        // Encrypt private key before storage
        let encrypted_private_key = self
            .encryption_service
            .encrypt_sensitive(&private_key.to_string(), "WALLET_KEY")?;

        let wallet = BlockchainWallet::new(
            omnibus_wallet_id,
            blockchain.to_string(),
            public_key.to_string(),
            Some(encrypted_private_key),
            index as i32,
        );

        // Store in database
        sqlx::query_as!(
            BlockchainWallet,
            r#"
            INSERT INTO blockchain_wallets 
            (id, omnibus_wallet_id, blockchain, public_key, private_key_encrypted, key_index, is_active, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
            wallet.id,
            wallet.omnibus_wallet_id,
            wallet.blockchain,
            wallet.public_key,
            wallet.private_key_encrypted,
            wallet.key_index,
            wallet.is_active,
            wallet.created_at,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::Database)?;

        Ok(wallet)
    }

    pub async fn get_private_key(&self, wallet_id: Uuid) -> Result<String, AppError> {
        let wallet = sqlx::query!(
            "SELECT private_key_encrypted FROM blockchain_wallets WHERE id = $1",
            wallet_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Wallet not found".into()),
            e => AppError::Database(e),
        })?;

        let private_key = self.encryption_service.decrypt_sensitive(
            wallet
                .private_key_encrypted
                .as_ref()
                .ok_or_else(|| AppError::NotFound("Private key not found".into()))?,
            "WALLET_KEY",
        )?;

        Ok(private_key)
    }
}

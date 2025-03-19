use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub encryption_key: String,
    pub blockchain_config: BlockchainConfig,
    pub kms_url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct BlockchainConfig {
    pub solana_rpc_url: String,
}

impl Config {
    pub fn init() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            kms_url: std::env::var("KMS_URL").expect("KMS_URL must be set"),
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .expect("PORT must be a number"),
            encryption_key: std::env::var("ENCRYPTION_KEY").expect("ENCRYPTION_KEY must be set"),
            blockchain_config: BlockchainConfig {
                solana_rpc_url: std::env::var("SOLANA_RPC_URL")
                    .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string()),
            },
        }
    }
}

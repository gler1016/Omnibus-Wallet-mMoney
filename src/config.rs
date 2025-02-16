use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database_url: String,
    pub rmq_url: String,
    pub port: u16,
    pub encryption_key: String,
    pub blockchain_config: BlockchainConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct BlockchainConfig {
    pub solana_rpc_url: String,
    pub hd_wallet_path: String,
}

impl Config {
    pub fn init() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            rmq_url: std::env::var("RMQ_URL").expect("RMQ_URL must be set"),
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .expect("PORT must be a number"),
            encryption_key: std::env::var("ENCRYPTION_KEY").expect("ENCRYPTION_KEY must be set"),
            blockchain_config: BlockchainConfig {
                solana_rpc_url: std::env::var("SOLANA_RPC_URL")
                    .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string()),
                hd_wallet_path: std::env::var("HD_WALLET_PATH")
                    .unwrap_or_else(|_| "m/44'/60'/0'/0/".to_string()),
            },
        }
    }
}

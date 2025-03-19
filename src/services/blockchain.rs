use crate::{error::AppError, models::BlockchainWallet};
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use thiserror::Error;
use uuid::Uuid;

pub struct BlockchainService {
    rpc_client: RpcClient,
}

impl BlockchainService {
    pub fn new(rpc_url: &str) -> Self {
        Self {
            rpc_client: RpcClient::new(rpc_url.to_string()),
        }
    }

    pub async fn get_blockchain_balance(&self, address: String) -> Result<f64, AppError> {
        let pubkey = Pubkey::from_str(&address)
            .map_err(|e| AppError::Validation(format!("Invalid address: {}", e)))?;

        let balance = self
            .rpc_client
            .get_balance(&pubkey)
            .map_err(|e| AppError::Blockchain(format!("Failed to get balance: {}", e)))?;

        Ok(balance as f64 / 1_000_000_000.0) // Convert lamports to SOL
    }
}

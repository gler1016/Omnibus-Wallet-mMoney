use crate::{error::AppError, models::BlockchainWallet};
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use thiserror::Error;
use uuid::Uuid;

/// Service for interacting with blockchain networks
pub struct BlockchainService {
    /// Solana RPC client for blockchain interactions
    rpc_client: RpcClient,
}

impl BlockchainService {
    /// Creates a new BlockchainService with Solana RPC connection
    ///
    /// # Arguments
    /// * `rpc_url` - URL of the Solana RPC node to connect to
    ///
    /// # Returns
    /// * `Self` - New BlockchainService instance
    pub fn new(rpc_url: &str) -> Self {
        Self {
            rpc_client: RpcClient::new(rpc_url.to_string()),
        }
    }

    /// Retrieves the on-chain balance for a Solana wallet address
    ///
    /// # Arguments
    /// * `address` - Solana wallet address as a string
    ///
    /// # Returns
    /// * `Result<f64, AppError>` - Balance in SOL (not lamports) or error
    pub async fn get_blockchain_balance(&self, address: String) -> Result<f64, AppError> {
        // Parse address string to Solana public key
        let pubkey = Pubkey::from_str(&address)
            .map_err(|e| AppError::Validation(format!("Invalid address: {}", e)))?;

        // Get balance from Solana RPC
        let balance = self
            .rpc_client
            .get_balance(&pubkey)
            .map_err(|e| AppError::Blockchain(format!("Failed to get balance: {}", e)))?;

        // Convert lamports to SOL (1 SOL = 10^9 lamports)
        Ok(balance as f64 / 1_000_000_000.0)
    }
}

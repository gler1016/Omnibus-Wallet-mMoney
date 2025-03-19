// Import handler modules
mod blockchain_wallet;
mod transaction;
mod user;
mod wallet;

// Re-export all handlers from submodules
pub use blockchain_wallet::*;
pub use transaction::*;
pub use user::*;
pub use wallet::*;

use crate::{
    config::Config,
    services::{BlockchainService, TransactionService, UserService, WalletService},
};
use solana_client::rpc_client::RpcClient;
use sqlx::PgPool;
use std::sync::Arc;

/// Application state shared across request handlers
///
/// Contains database connection, configuration, and service instances
/// Wrapped in Arc for thread-safe sharing across handlers
#[derive(Clone)]
pub struct AppState {
    /// Database connection pool
    pub pool: Arc<PgPool>,

    /// Application configuration
    pub config: Arc<Config>,

    /// Solana RPC client for blockchain interactions
    pub rpc_client: Arc<RpcClient>,

    /// Service for wallet management operations
    pub wallet_service: Arc<WalletService>,

    /// Service for blockchain operations
    pub blockchain_service: Arc<BlockchainService>,

    /// Service for transaction operations
    pub transaction_service: Arc<TransactionService>,

    /// Service for user management operations
    pub user_service: Arc<UserService>,
}

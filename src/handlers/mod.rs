mod blockchain_wallet;
mod transaction;
mod user;
mod wallet;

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

#[derive(Clone)]
pub struct AppState {
    pub pool: Arc<PgPool>,
    pub config: Arc<Config>,
    pub rpc_client: Arc<RpcClient>,
    pub wallet_service: Arc<WalletService>,
    pub blockchain_service: Arc<BlockchainService>,
    pub transaction_service: Arc<TransactionService>,
    pub user_service: Arc<UserService>,
}

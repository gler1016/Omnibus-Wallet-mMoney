use super::AppState;

use crate::{
    error::AppError,
    models::{BlockchainWallet, Wallet},
    schema::request::CreateWalletRequest,
};
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;

/// Handler for retrieving blockchain wallet balance
///
/// Retrieves the on-chain balance for a given blockchain address
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path((_currency, address))` - Path parameters containing currency and blockchain address
///
/// # Returns
/// * `Result<Json<f64>, AppError>` - Wallet balance as float or error
pub async fn get_blockchain_balance(
    State(state): State<AppState>,
    Path((_currency, address)): Path<(String, String)>,
) -> Result<Json<f64>, AppError> {
    // Call blockchain service to fetch on-chain balance
    let balance: f64 = state
        .blockchain_service
        .get_blockchain_balance(address)
        .await?;

    Ok(Json(balance))
}

/// Handler for retrieving a blockchain wallet by ID
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(id)` - Blockchain wallet UUID
///
/// # Returns
/// * `Result<Json<BlockchainWallet>, AppError>` - Blockchain wallet or error
pub async fn get_blockchain_wallet(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<BlockchainWallet>, AppError> {
    // Fetch blockchain wallet by ID from wallet service
    let wallet: BlockchainWallet = state.wallet_service.get_blockchain_wallet(id).await?;

    Ok(Json(wallet))
}

/// Handler for listing all blockchain wallets
///
/// # Arguments
/// * `State(state)` - Application state containing services
///
/// # Returns
/// * `Result<Json<Vec<BlockchainWallet>>, AppError>` - List of blockchain wallets or error
pub async fn list_blockchain_wallets(
    State(state): State<AppState>,
) -> Result<Json<Vec<BlockchainWallet>>, AppError> {
    // Fetch all blockchain wallets from wallet service
    let wallets = state.wallet_service.list_blockchain_wallets().await?;

    Ok(Json(wallets))
}

/// Handler for deleting a blockchain wallet
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(wallet_id)` - Blockchain wallet UUID to delete
///
/// # Returns
/// * `Result<Json<serde_json::Value>, AppError>` - Success message or error
pub async fn delete_blockchain_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Delete blockchain wallet by ID
    let response: &str = state
        .wallet_service
        .delete_blockchain_wallet(wallet_id)
        .await?;

    // Return success message as JSON
    Ok(Json(serde_json::json! ({
        "message": response
    })))
}

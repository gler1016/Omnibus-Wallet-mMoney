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

/// Handler for creating a new wallet
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Json(wallet)` - Wallet creation request data from request body
///
/// # Returns
/// * `Result<Json<Wallet>, AppError>` - Created wallet or error
pub async fn create_wallet(
    State(state): State<AppState>,
    Json(wallet): Json<CreateWalletRequest>,
) -> Result<Json<Wallet>, AppError> {
    // Create wallet using wallet service
    let wallet = state.wallet_service.create_wallet(wallet).await?;

    Ok(Json(wallet))
}

/// Handler for retrieving a wallet by ID
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(wallet_id)` - Wallet UUID to retrieve
///
/// # Returns
/// * `Result<Json<Wallet>, AppError>` - Wallet or error
pub async fn get_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<Uuid>,
) -> Result<Json<Wallet>, AppError> {
    // Fetch wallet by ID
    let wallet: Wallet = state.wallet_service.get_wallet(wallet_id).await?;

    Ok(Json(wallet))
}

/// Handler for listing all wallets
///
/// # Arguments
/// * `State(state)` - Application state containing services
///
/// # Returns
/// * `Result<Json<Vec<Wallet>>, AppError>` - List of all wallets or error
pub async fn list_wallets(State(state): State<AppState>) -> Result<Json<Vec<Wallet>>, AppError> {
    // Fetch all wallets
    let wallets = state.wallet_service.list_wallets().await?;

    Ok(Json(wallets))
}

/// Handler for deleting a wallet
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(wallet_id)` - Wallet UUID to delete
///
/// # Returns
/// * `Result<Json<serde_json::Value>, AppError>` - Success message or error
pub async fn delete_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Delete wallet by ID
    let response: &str = state.wallet_service.delete_wallet(wallet_id).await?;

    // Return success message as JSON
    Ok(Json(serde_json::json! ({
        "message": response
    })))
}

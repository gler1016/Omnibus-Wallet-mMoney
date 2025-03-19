use super::AppState;

use crate::{
    error::AppError,
    models::{BlockchainWallet, Wallet},
    schema::{CreateUserWalletRequest, GetUserBalanceResponse, UpdateUserBalanceRequest},
};
use axum::{
    extract::{Path, State},
    Json,
};
use bigdecimal::{BigDecimal, Zero};

/// Handler for creating a new blockchain wallet for a user
///
/// Creates both a virtual wallet and an associated blockchain wallet for a user
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(user_id)` - User ID to create wallet for
/// * `Json(wallet)` - Wallet creation request data from request body
///
/// # Returns
/// * `Result<Json<BlockchainWallet>, AppError>` - Created blockchain wallet or error
pub async fn create_user_wallet(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(wallet): Json<CreateUserWalletRequest>,
) -> Result<Json<BlockchainWallet>, AppError> {
    // Create or fetch existing user
    let user = state.user_service.create_user(user_id).await?;

    // Create wallet for the user
    let wallet = state
        .wallet_service
        .create_user_wallet(user, wallet)
        .await?;

    Ok(Json(wallet))
}

/// Handler for retrieving all wallets for a specific user
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(user_id)` - User ID to get wallets for
///
/// # Returns
/// * `Result<Json<Vec<Wallet>>, AppError>` - List of user's wallets or error
pub async fn get_user_wallets(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Vec<Wallet>>, AppError> {
    // Fetch all wallets for the user
    let wallets = state.wallet_service.get_user_wallets(user_id).await?;

    Ok(Json(wallets))
}

/// Handler for retrieving total balance across all user wallets
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(user_id)` - User ID to get balance for
///
/// # Returns
/// * `Result<Json<GetUserBalanceResponse>, AppError>` - User balance response or error
pub async fn get_balance(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<GetUserBalanceResponse>, AppError> {
    // Fetch all wallets for the user
    let wallets = state.wallet_service.get_user_wallets(user_id).await?;

    // Calculate total balance across all wallets
    let total = wallets
        .iter()
        .fold(BigDecimal::zero(), |acc, wallet| acc + &wallet.balance);

    // Construct response with wallets and total balance
    let response = GetUserBalanceResponse {
        wallets,
        total_balance: total,
    };
    Ok(Json(response))
}

/// Handler for updating a user's wallet balance
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(user_id)` - User ID to update balance for
/// * `Json(new_balance)` - Balance update request data from request body
///
/// # Returns
/// * `Result<Json<Wallet>, AppError>` - Updated wallet or error
pub async fn update_user_balance(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(new_balance): Json<UpdateUserBalanceRequest>,
) -> Result<Json<Wallet>, AppError> {
    // Update user's wallet balance
    let wallet_update = state
        .wallet_service
        .update_user_balance(user_id, new_balance)
        .await?;

    Ok(Json(wallet_update))
}

/// Handler for retrieving a user's blockchain wallet for a specific currency
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path((currency, user_id))` - Currency and user ID to get blockchain wallet for
///
/// # Returns
/// * `Result<Json<BlockchainWallet>, AppError>` - User's blockchain wallet or error
pub async fn get_user_blockchain_wallet(
    State(state): State<AppState>,
    Path((currency, user_id)): Path<(String, String)>,
) -> Result<Json<BlockchainWallet>, AppError> {
    // Fetch user's blockchain wallet for the currency
    let wallet: BlockchainWallet = state
        .wallet_service
        .get_user_blockchain_wallet(&currency, &user_id)
        .await?;

    Ok(Json(wallet))
}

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

pub async fn create_user_wallet(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(wallet): Json<CreateUserWalletRequest>,
) -> Result<Json<BlockchainWallet>, AppError> {
    let user = state.user_service.create_user(user_id).await?;

    let wallet = state
        .wallet_service
        .create_user_wallet(user, wallet)
        .await?;

    Ok(Json(wallet))
}

pub async fn get_user_wallets(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Vec<Wallet>>, AppError> {
    let wallets = state.wallet_service.get_user_wallets(user_id).await?;

    Ok(Json(wallets))
}

pub async fn get_balance(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<GetUserBalanceResponse>, AppError> {
    let wallets = state.wallet_service.get_user_wallets(user_id).await?;

    let total = wallets
        .iter()
        .fold(BigDecimal::zero(), |acc, wallet| acc + &wallet.balance);

    let response = GetUserBalanceResponse {
        wallets,
        total_balance: total,
    };
    Ok(Json(response))
}

pub async fn update_user_balance(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(new_balance): Json<UpdateUserBalanceRequest>,
) -> Result<Json<Wallet>, AppError> {
    let wallet_update = state
        .wallet_service
        .update_user_balance(user_id, new_balance)
        .await?;

    Ok(Json(wallet_update))
}

pub async fn get_user_blockchain_wallet(
    State(state): State<AppState>,
    Path((currency, user_id)): Path<(String, String)>,
) -> Result<Json<BlockchainWallet>, AppError> {
    let wallet: BlockchainWallet = state
        .wallet_service
        .get_user_blockchain_wallet(&currency, &user_id)
        .await?;

    Ok(Json(wallet))
}

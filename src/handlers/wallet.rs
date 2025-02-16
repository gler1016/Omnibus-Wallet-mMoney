use super::AppState;

use crate::{
    error::AppError,
    models::{BlockchainWallet, Wallet},
    schema::request::CreateWalletRequest,
    utils::blockchain::generate_keypair,
};
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;

pub async fn create_wallet(
    State(state): State<AppState>,
    Json(wallet): Json<CreateWalletRequest>,
) -> Result<Json<Wallet>, AppError> {
    let wallet = state.wallet_service.create_wallet(wallet).await?;

    Ok(Json(wallet))
}

pub async fn get_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<Uuid>,
) -> Result<Json<Wallet>, AppError> {
    let wallet: Wallet = state.wallet_service.get_wallet(wallet_id).await?;

    Ok(Json(wallet))
}

pub async fn list_wallets(State(state): State<AppState>) -> Result<Json<Vec<Wallet>>, AppError> {
    let wallets = state.wallet_service.list_wallets().await?;

    Ok(Json(wallets))
}

pub async fn delete_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let response: &str = state.wallet_service.delete_wallet(wallet_id).await?;

    Ok(Json(serde_json::json! ({
        "message": response
    })))
}

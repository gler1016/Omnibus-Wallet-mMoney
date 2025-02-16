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

pub async fn get_blockchain_balance(
    State(state): State<AppState>,
    Path((_currency, address)): Path<(String, String)>,
) -> Result<Json<f64>, AppError> {
    let balance: f64 = state
        .blockchain_service
        .get_blockchain_balance(address)
        .await?;

    Ok(Json(balance))
}

pub async fn get_blockchain_wallet(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<BlockchainWallet>, AppError> {
    let wallet: BlockchainWallet = state.wallet_service.get_blockchain_wallet(id).await?;

    Ok(Json(wallet))
}

pub async fn list_blockchain_wallets(
    State(state): State<AppState>,
) -> Result<Json<Vec<BlockchainWallet>>, AppError> {
    let wallets = state.wallet_service.list_blockchain_wallets().await?;

    Ok(Json(wallets))
}

pub async fn delete_blockchain_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let response: &str = state
        .wallet_service
        .delete_blockchain_wallet(wallet_id)
        .await?;

    Ok(Json(serde_json::json! ({
        "message": response
    })))
}

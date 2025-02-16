use super::AppState;
use crate::{error::AppError, models::Transaction, schema::CreateTransactionRequest};
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;

pub async fn create_transaction(
    State(state): State<AppState>,
    Json(transaction): Json<CreateTransactionRequest>,
) -> Result<Json<Transaction>, AppError> {
    let transaction = state
        .transaction_service
        .create_transaction(transaction)
        .await?;

    Ok(Json(transaction))
}

pub async fn get_wallet_transactions(
    State(state): State<AppState>,
    Path(wallet_id): Path<Uuid>,
) -> Result<Json<Vec<Transaction>>, AppError> {
    let transactions = state
        .transaction_service
        .get_wallet_transactions(wallet_id)
        .await?;

    Ok(Json(transactions))
}

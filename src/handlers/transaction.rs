use super::AppState;
use crate::{error::AppError, models::Transaction, schema::CreateTransactionRequest};
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;

/// Handler for creating a new transaction
///
/// Creates a transaction between wallets, transferring funds from one wallet to another
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Json(transaction)` - Transaction creation request data from request body
///
/// # Returns
/// * `Result<Json<Transaction>, AppError>` - Created transaction or error
pub async fn create_transaction(
    State(state): State<AppState>,
    Json(transaction): Json<CreateTransactionRequest>,
) -> Result<Json<Transaction>, AppError> {
    // Create transaction using transaction service
    let transaction = state
        .transaction_service
        .create_transaction(transaction)
        .await?;

    Ok(Json(transaction))
}

/// Handler for retrieving all transactions for a specific wallet
///
/// # Arguments
/// * `State(state)` - Application state containing services
/// * `Path(wallet_id)` - Wallet UUID to get transactions for
///
/// # Returns
/// * `Result<Json<Vec<Transaction>>, AppError>` - List of transactions or error
pub async fn get_wallet_transactions(
    State(state): State<AppState>,
    Path(wallet_id): Path<Uuid>,
) -> Result<Json<Vec<Transaction>>, AppError> {
    // Fetch all transactions for the wallet
    let transactions = state
        .transaction_service
        .get_wallet_transactions(wallet_id)
        .await?;

    Ok(Json(transactions))
}

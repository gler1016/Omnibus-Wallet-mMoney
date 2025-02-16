use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateWalletRequest {
    pub user_id: String,
    pub account_id: i32,
    pub currency: String,
    pub wallet_type: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateUserWalletRequest {
    pub currency: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateUserBalanceRequest {
    pub currency: String,
    pub amount: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateTransactionRequest {
    pub from_wallet_id: Uuid,
    pub to_wallet_id: Uuid,
    pub amount: i64,
    pub currency: String,
    pub transaction_type: String,
}

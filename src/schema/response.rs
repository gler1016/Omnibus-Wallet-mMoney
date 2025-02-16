use crate::models::Wallet;
use bigdecimal::BigDecimal;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct WalletInfoResponse {
    pub balance: f64,
    pub executable: bool,
}

#[derive(Serialize)]
pub struct GetUserBalanceResponse {
    pub wallets: Vec<Wallet>,
    pub total_balance: BigDecimal,
}

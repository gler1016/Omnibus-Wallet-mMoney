use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sqlx::FromRow;
use uuid::Uuid;

pub enum WalletType {
    USER,
    OMNIBUS,
    FEE,
}

impl WalletType {
    pub fn as_str(&self) -> &'static str {
        match self {
            WalletType::USER => "USER",
            WalletType::OMNIBUS => "OMNIBUS",
            WalletType::FEE => "FEE",
        }
    }
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct Wallet {
    pub id: Uuid,
    pub user_id: String,
    pub currency: String,
    pub balance: i64,
    pub frozen_balance: i64,
    pub wallet_type: String,
    #[serde(rename = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct BlockchainWallet {
    pub id: Uuid,
    pub omnibus_wallet_id: Uuid,
    pub blockchain: String,
    pub public_key: String,
    pub private_key_encrypted: Option<String>,
    pub key_index: i32,
    pub token_account_last_signatures: Option<JsonValue>,
    pub is_active: bool,
    #[serde(rename = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,
}

impl Wallet {
    pub fn new(user_id: String, currency: String, wallet_type: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            currency,
            balance: 0,
            frozen_balance: 0,
            wallet_type,
            created_at: Some(Utc::now()),
            updated_at: Some(Utc::now()),
        }
    }
}

impl BlockchainWallet {
    pub fn new(
        omnibus_wallet_id: Uuid,
        blockchain: String,
        public_key: String,
        private_key_encrypted: Option<String>,
        key_index: i32,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            omnibus_wallet_id,
            blockchain,
            public_key,
            private_key_encrypted,
            key_index,
            token_account_last_signatures: None,
            is_active: true,
            created_at: Some(Utc::now()),
        }
    }
}

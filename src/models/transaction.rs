use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, FromRow, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct Transaction {
    pub id: Uuid,
    pub from_wallet_id: Uuid,
    pub to_wallet_id: Uuid,
    pub amount: i64,
    pub currency: String,
    pub transaction_type: String,
    pub status: String,
    pub reference_id: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct TransactionStatusHistory {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub status: String,
    pub notes: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct BlockchainTransaction {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub blockchain: String,
    pub from_address: String,
    pub to_address: String,
    pub amount: f64,
    pub fee: Option<f64>,
    pub tx_hash: Option<String>,
    pub block_number: Option<i64>,
    pub status: String,
    #[serde(rename = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct BalanceSnapshot {
    pub id: Uuid,
    pub wallet_id: Uuid,
    pub balance: f64,
    pub snapshot_time: DateTime<Utc>,
    pub reconciled: bool,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct AuditLog {
    pub id: Uuid,
    pub user_id: Uuid,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub old_value: Option<serde_json::Value>,
    pub new_value: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,
}

impl Transaction {
    pub fn new(
        from_wallet_id: Uuid,
        to_wallet_id: Uuid,
        amount: i64,
        currency: String,
        transaction_type: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            from_wallet_id,
            to_wallet_id,
            amount,
            currency,
            transaction_type,
            status: "PENDING".to_string(),
            reference_id: None,
            created_at: Some(Utc::now()),
            updated_at: Some(Utc::now()),
        }
    }
}

impl TransactionStatusHistory {
    pub fn new(transaction_id: Uuid, status: String, notes: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            transaction_id,
            status,
            notes,
            created_at: Some(Utc::now()),
        }
    }
}

impl BlockchainTransaction {
    pub fn new(
        transaction_id: Uuid,
        blockchain: String,
        from_address: String,
        to_address: String,
        amount: f64,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            transaction_id,
            blockchain,
            from_address,
            to_address,
            amount,
            fee: None,
            tx_hash: None,
            block_number: None,
            status: "PENDING".to_string(),
            created_at: Some(Utc::now()),
            updated_at: Some(Utc::now()),
        }
    }
}

impl BalanceSnapshot {
    pub fn new(wallet_id: Uuid, balance: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            wallet_id,
            balance,
            snapshot_time: Utc::now(),
            reconciled: false,
        }
    }
}

impl AuditLog {
    pub fn new(
        user_id: Uuid,
        action: String,
        entity_type: String,
        entity_id: Uuid,
        old_value: Option<serde_json::Value>,
        new_value: Option<serde_json::Value>,
        ip_address: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            action,
            entity_type,
            entity_id,
            old_value,
            new_value,
            ip_address,
            created_at: Some(Utc::now()),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TokenTransfer {
    pub mint: String,
    pub from: String,
    pub to: String,
    pub amount: String,
    pub timestamp: DateTime<Utc>,
}

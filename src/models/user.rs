use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub mmoney_id: String,
    pub account_id: i32,
    #[serde(rename = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,
}

impl User {
    pub fn new(mmoney_id: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            mmoney_id,
            account_id: 0,
            created_at: Some(Utc::now()),
            updated_at: Some(Utc::now()),
        }
    }
}

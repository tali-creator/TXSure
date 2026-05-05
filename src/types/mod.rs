use serde::{Deserialize, Serialize};

// Existing struct — unchanged
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionDetails {
    pub signature: String,
    pub from: String,
    pub to: String,
    pub amount_lamports: u64,
    pub amount_sol: f64,
    pub success: bool,
    pub timestamp: Option<i64>,
    pub block_time: Option<u64>,
    pub slot: Option<u64>,
    pub fee: Option<u64>,
    pub status: String,
}

impl TransactionDetails {
    pub fn to_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

// New structs for advanced features
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TransactionInfo {
    pub signature: String,
    pub from: String,
    pub to: String,
    pub amount_lamports: u64,
    pub amount_sol: f64,
    pub success: bool,
    pub timestamp: Option<i64>,
    pub block_time: Option<u64>,
    pub slot: Option<u64>,
    pub fee: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: Option<i64>,
    pub end: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ScanStatus {
    Active,
    Stopped,
    TransactionFound(TransactionInfo),
    Error(String),
}

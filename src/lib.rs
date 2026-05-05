// Modules
pub mod cli;
pub mod client;
pub mod core;
pub mod error;
pub mod query;
pub mod scanner;
pub mod types;

// Re-exports
pub use crate::client::SolanaClient;
pub use crate::core::{extract_transfers, verify_transaction, wait_for_transaction};
pub use crate::error::TxSureError;
pub use crate::query::{
    get_latest_transactions_for_wallet, get_transactions_for_receiver_in_time_range,
};
pub use crate::scanner::TransactionScanner;
pub use crate::types::{ScanStatus, TimeRange, TransactionDetails, TransactionInfo};

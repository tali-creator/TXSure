pub mod client;
pub mod error;
pub mod query;
pub mod scanner;
pub mod types;
pub mod verify;
pub mod wait;

pub use crate::client::SolanaClient;
pub use crate::error::TxSureError;
pub use crate::query::{get_latest_transactions_for_wallet, get_transactions_for_receiver_in_time_range};
pub use crate::scanner::TransactionScanner;
pub use crate::types::{ScanStatus, TimeRange, TransactionDetails, TransactionInfo};
pub use crate::verify::verify_transaction;
pub use crate::wait::wait_for_transaction;
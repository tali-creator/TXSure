use thiserror::Error;

#[derive(Debug, Error)]
pub enum TxSureError {
    #[error("HTTP request failed: {0}")]
    HttpError(String),

    #[error("RPC returned error: {0}")]
    RpcError(String),

    #[error("HTTP status error: {0}")]
    HttpStatusError(u16),

    #[error("Failed to parse JSON response: {0}")]
    JsonParseError(String),

    #[error("Missing 'result' field in RPC response")]
    MissingResultField,

    #[error("Transaction not found or not confirmed")]
    TransactionNotFound,

    #[error("Invalid transaction format: {0}")]
    InvalidTransactionFormat(String),

    #[error("Rate limited by RPC provider")]
    RateLimited,

    #[error("Network error: {0}")]
    NetworkError(String),
}

impl From<reqwest::Error> for TxSureError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            TxSureError::NetworkError("Request timeout".to_string())
        } else if err.is_connect() {
            TxSureError::NetworkError("Connection failed".to_string())
        } else {
            TxSureError::HttpError(err.to_string())
        }
    }
}

impl TxSureError {
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            TxSureError::RateLimited
                | TxSureError::NetworkError(_)
                | TxSureError::HttpStatusError(429)
                | TxSureError::HttpError(_)
        )
    }

    pub fn is_transient(&self) -> bool {
        self.is_retryable()
    }
}

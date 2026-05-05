use crate::client::SolanaClient;
use crate::core::verify::verify_transaction;
use crate::error::TxSureError;
use crate::types::TransactionDetails;
use tokio::time::{Duration, Instant, sleep};

pub async fn wait_for_transaction(
    client: &SolanaClient,
    from: &str,
    to: &str,
    amount: u64,
    timeout_secs: u64,
) -> Result<Option<TransactionDetails>, TxSureError> {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);

    loop {
        match verify_transaction(client, from, to, amount).await {
            Ok(Some(details)) => return Ok(Some(details)),
            Ok(None) => {}
            Err(e) if e.is_retryable() => {
                // Transient error - continue polling
            }
            Err(e) => return Err(e),
        }

        if Instant::now() >= deadline {
            return Ok(None);
        }

        sleep(Duration::from_secs(3)).await;
    }
}

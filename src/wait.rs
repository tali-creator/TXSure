use tokio::time::{sleep, Duration, Instant};
use crate::client::SolanaClient;
use crate::verify::verify_transaction;

pub async fn wait_for_transaction(
    client: &SolanaClient,
    from: &str,
    to: &str,
    amount: u64,
    timeout_secs: u64,
) -> Result<bool, String> {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);

    loop {
        let found = match verify_transaction(client, from, to, amount).await {
            Ok(v) => v,
            Err(_) => false,
        };

        if found {
            return Ok(true);
        }

        let now = Instant::now();

        if now >= deadline {
            return Ok(false);
        }

        let remaining = deadline - now;
        let sleep_time = if remaining > Duration::from_secs(3) {
            Duration::from_secs(3)
        } else {
            remaining
        };

        sleep(sleep_time).await;
    }
}
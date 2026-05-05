use tx_sure::client::SolanaClient;
use tx_sure::core::wait_for_transaction;

const DEVNET_RPC: &str = "https://api.devnet.solana.com";

#[tokio::test]
async fn test_wait_timeout() {
    let client = SolanaClient::new(DEVNET_RPC);

    let result = wait_for_transaction(
        &client,
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB",
        999999999,
        3, // 3 second timeout - expires fast
    )
    .await;

    assert!(matches!(result, Ok(None) | Err(_)));
}

/// This test requires a real pre-existing transaction on Devnet.
/// To run: set up wallets, send a transaction, update the constants below,
/// then run with: cargo test test_wait_finds_existing -- --ignored
#[tokio::test]
async fn test_wait_finds_existing() {
    let client = SolanaClient::new(DEVNET_RPC);

    // Replace these with real devnet wallet addresses and amount
    let from = "CPY44bxSuBNYmLTfXr7jVasvCjebb3uFqUAJNfVJ615D";
    let to = "CPY44bxSuBNYmLTfXr7jVasvCjebb3uFqUAJNfVJ615D";
    let amount: u64 = 1000000000;

    let result = wait_for_transaction(&client, from, to, amount, 10).await;
    assert!(matches!(result, Ok(Some(_))));
}

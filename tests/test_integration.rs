use tx_sure::client::SolanaClient;
use tx_sure::core::extract_transfers;
use tx_sure::core::verify_transaction;
use tx_sure::error::TxSureError;

const DEVNET_RPC: &str = "https://api.devnet.solana.com";
const TEST_WALLET: &str = "CPY44bxSuBNYmLTfXr7jVasvCjebb3uFqUAJNfVJ615D";

#[tokio::test]
async fn test_verify_real_transaction() {
    let client = SolanaClient::new(DEVNET_RPC);

    // Get recent signatures for the test wallet
    let signatures = client.get_signatures_for_address(TEST_WALLET, 10).await;
    assert!(signatures.is_ok(), "Should fetch signatures without error");

    let sigs = signatures.unwrap();
    if sigs.is_empty() {
        println!("No transactions found for wallet: {}", TEST_WALLET);
        return;
    }

    println!("Found {} transactions for wallet", sigs.len());

    // Test each signature to verify we can fetch and parse it
    for sig in sigs.iter().take(3) {
        let tx = client.get_transaction(sig).await;
        assert!(tx.is_ok(), "Should fetch transaction: {}", sig);

        let transfers = extract_transfers(&tx.unwrap());
        println!("Transaction {} has {} transfers", sig, transfers.len());

        // Just assert it doesn't panic and returns a vec
        let _ = transfers;
    }
}

#[tokio::test]
async fn test_verify_self_transfer() {
    let client = SolanaClient::new(DEVNET_RPC);

    let self_transfer_amounts = [1000000000, 2000000000];

    for amount in self_transfer_amounts {
        match verify_transaction(&client, TEST_WALLET, TEST_WALLET, amount).await {
            Ok(Some(details)) => {
                println!("✅ Found self-transfer of {} lamports", amount);
                println!("   Signature: {}", details.signature);
                println!("   Block time: {:?}", details.block_time);
            }
            Ok(None) => println!("❌ No self-transfer of {} lamports found", amount),
            Err(e) => println!("⚠️ Error checking self-transfer: {}", e),
        }
    }
}
#[tokio::test]
async fn test_verify_no_match() {
    let client = SolanaClient::new(DEVNET_RPC);

    // Use completely random non-existent addresses
    let result = verify_transaction(
        &client,
        "11111111111111111111111111111111111111111111", // System Program address (won't have sent)
        "22222222222222222222222222222222222222222222",
        999999999,
    )
    .await;

    // Should return None or RPC error (since addresses are invalid)
    match result {
        Ok(None) => println!("✅ Correctly returned None for non-existent transaction"),
        Err(e) => println!("⚠️ Got error (expected for invalid addresses): {}", e),
        Ok(Some(_)) => panic!("Should not find a transaction with random addresses"),
    }
}

#[tokio::test]
async fn test_invalid_rpc_url() {
    let client = SolanaClient::new("https://invalid.invalid.url.xyz");

    let result = client.rpc_call("getHealth", serde_json::json!([])).await;

    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        matches!(
            err,
            TxSureError::NetworkError(_) | TxSureError::HttpError(_)
        ),
        "Expected a network or HTTP error, got: {:?}",
        err
    );
    println!("✅ Invalid RPC URL correctly returned error: {}", err);
}

#[tokio::test]
async fn test_invalid_address_format() {
    let client = SolanaClient::new(DEVNET_RPC);

    let result = client
        .get_signatures_for_address("not-a-valid-base58-address!!", 5)
        .await;

    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TxSureError::RpcError(_)));
    println!("✅ Invalid address format correctly returned RPC error");
}

#[tokio::test]
async fn test_get_transaction_by_signature() {
    let client = SolanaClient::new(DEVNET_RPC);

    // First get some signatures
    let signatures = client.get_signatures_for_address(TEST_WALLET, 5).await;

    if let Ok(sigs) = signatures {
        if !sigs.is_empty() {
            // Test fetching a specific transaction
            let tx = client.get_transaction(&sigs[0]).await;
            assert!(tx.is_ok(), "Should fetch transaction by signature");

            let tx_value = tx.unwrap();
            let transfers = extract_transfers(&tx_value);
            println!(
                "✅ Successfully fetched transaction with {} transfers",
                transfers.len()
            );
        } else {
            println!("⚠️ No signatures found to test get_transaction");
        }
    }
}

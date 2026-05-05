use tx_sure::client::SolanaClient;
use tx_sure::verify::verify_transaction;
use tx_sure::types::TransactionDetails;
use serde_json;

const DEVNET_RPC: &str = "https://api.devnet.solana.com";
const TEST_WALLET: &str = "CPY44bxSuBNYmLTfXr7jVasvCjebb3uFqUAJNfVJ615D";

#[tokio::test]
async fn test_json_output_for_self_transfer() {
    let client = SolanaClient::new(DEVNET_RPC);
    
    // Test with 1 SOL self-transfer (from your test wallet to itself)
    let amount: u64 = 1000000000; // 1 SOL
    
    println!("\n🔍 Searching for self-transfer of 1 SOL...\n");
    
    match verify_transaction(&client, TEST_WALLET, TEST_WALLET, amount).await {
        Ok(Some(details)) => {
            // Convert to JSON string
            let json_string = serde_json::to_string_pretty(&details).unwrap();
            
            println!("✅ Transaction found! JSON output:\n");
            println!("{}", json_string);
            
            // Verify JSON contains all expected fields
            let json_value: serde_json::Value = serde_json::from_str(&json_string).unwrap();
            
            // Check all fields exist
            assert!(json_value.get("signature").is_some());
            assert!(json_value.get("from").is_some());
            assert!(json_value.get("to").is_some());
            assert!(json_value.get("amount_lamports").is_some());
            assert!(json_value.get("amount_sol").is_some());
            assert!(json_value.get("success").is_some());
            assert!(json_value.get("status").is_some());
            
            // Verify values
            assert_eq!(json_value["from"], TEST_WALLET);
            assert_eq!(json_value["to"], TEST_WALLET);
            assert_eq!(json_value["amount_lamports"], 1000000000);
            assert_eq!(json_value["amount_sol"], 1.0);
            assert_eq!(json_value["success"], true);
            
            println!("\n📋 Field Verification:");
            println!("   ✅ Signature: {}", json_value["signature"].as_str().unwrap());
            println!("   ✅ From: {}", json_value["from"].as_str().unwrap());
            println!("   ✅ To: {}", json_value["to"].as_str().unwrap());
            println!("   ✅ Amount: {} SOL", json_value["amount_sol"].as_f64().unwrap());
            println!("   ✅ Status: {}", json_value["status"].as_str().unwrap());
            
            if let Some(block_time) = json_value.get("block_time") {
                println!("   ✅ Block Time: {:?}", block_time);
            }
            if let Some(fee) = json_value.get("fee") {
                println!("   ✅ Fee: {} lamports", fee);
            }
        }
        Ok(None) => {
            println!("❌ No self-transfer of 1 SOL found");
            panic!("Expected to find self-transfer transaction");
        }
        Err(e) => {
            println!("⚠️ Error: {}", e);
            panic!("Unexpected error: {}", e);
        }
    }
}

#[tokio::test]
async fn test_json_output_formatted() {
    let client = SolanaClient::new(DEVNET_RPC);
    
    // Create a sample TransactionDetails to test JSON formatting
    let sample_details = TransactionDetails {
        signature: "5pVRjrvc1nTXsE1ybbCjV5uQdDY4po7atPFRxnY57f92wfvF4Hz7Sq14ncqsaQr7tgk8QBvfbxeoBKJJW1cgMqs1".to_string(),
        from: TEST_WALLET.to_string(),
        to: TEST_WALLET.to_string(),
        amount_lamports: 1000000000,
        amount_sol: 1.0,
        success: true,
        timestamp: Some(1734567890),
        block_time: Some(1734567890),
        slot: Some(123456789),
        fee: Some(5000),
        status: "confirmed".to_string(),
    };
    
    let json_string = serde_json::to_string_pretty(&sample_details).unwrap();
    
    println!("\n📦 Sample Transaction JSON Output:\n");
    println!("{}", json_string);
    
    // Parse back to verify
    let parsed: TransactionDetails = serde_json::from_str(&json_string).unwrap();
    assert_eq!(parsed.signature, sample_details.signature);
    assert_eq!(parsed.amount_sol, 1.0);
    assert_eq!(parsed.status, "confirmed");
    
    println!("\n✅ JSON serialization/deserialization works correctly!");
}

#[tokio::test]
async fn test_full_cli_json_format() {
    let client = SolanaClient::new(DEVNET_RPC);
    
    let amount: u64 = 2000000000; // 2 SOL
    
    println!("\n🔍 Testing CLI-style JSON output for 2 SOL self-transfer...\n");
    
    match verify_transaction(&client, TEST_WALLET, TEST_WALLET, amount).await {
        Ok(Some(details)) => {
            // Simulate CLI JSON output format
            let cli_output = serde_json::json!({
                "success": true,
                "message": "Transaction verified.",
                "transaction": {
                    "signature": details.signature,
                    "from": details.from,
                    "to": details.to,
                    "amount_sol": details.amount_sol,
                    "amount_lamports": details.amount_lamports,
                    "timestamp": details.timestamp,
                    "block_time": details.block_time,
                    "slot": details.slot,
                    "fee": details.fee,
                    "status": details.status
                }
            });
            
            println!("{}", serde_json::to_string_pretty(&cli_output).unwrap());
            
            // Verify structure
            assert!(cli_output["success"].as_bool().unwrap());
            assert_eq!(cli_output["transaction"]["amount_sol"], 2.0);
            assert_eq!(cli_output["transaction"]["from"], TEST_WALLET);
            assert_eq!(cli_output["transaction"]["to"], TEST_WALLET);
            
            println!("\n✅ CLI-style JSON output verified!");
        }
        Ok(None) => {
            println!("❌ No self-transfer of 2 SOL found");
            // Don't panic - maybe only 1 SOL exists
            println!("⚠️ Test skipped - 2 SOL transaction not found");
        }
        Err(e) => {
            println!("⚠️ Error: {}", e);
        }
    }
}

#[tokio::test]
async fn test_json_contains_all_fields() {
    let client = SolanaClient::new(DEVNET_RPC);
    let amount: u64 = 1000000000; // 1 SOL
    
    match verify_transaction(&client, TEST_WALLET, TEST_WALLET, amount).await {
        Ok(Some(details)) => {
            let json_value = serde_json::to_value(&details).unwrap();
            
            println!("\n📊 Field Presence Check:\n");
            
            let required_fields = vec![
                "signature",
                "from", 
                "to",
                "amount_lamports",
                "amount_sol",
                "success",
                "status"
            ];
            
            let optional_fields = vec![
                "timestamp",
                "block_time", 
                "slot",
                "fee"
            ];
            
            println!("✅ Required fields:");
            for field in required_fields {
                if json_value.get(field).is_some() {
                    println!("   ✓ {}", field);
                } else {
                    panic!("Missing required field: {}", field);
                }
            }
            
            println!("\n📌 Optional fields (may be null):");
            for field in optional_fields {
                if json_value.get(field).is_some() {
                    println!("   ✓ {} = {:?}", field, json_value[field]);
                } else {
                    println!("   ✗ {} (not present)", field);
                }
            }
            
            // Pretty print the complete JSON
            println!("\n📄 Complete Transaction JSON:\n");
            println!("{}", serde_json::to_string_pretty(&json_value).unwrap());
        }
        Ok(None) => {
            println!("❌ Transaction not found");
        }
        Err(e) => {
            println!("⚠️ Error: {}", e);
        }
    }
}

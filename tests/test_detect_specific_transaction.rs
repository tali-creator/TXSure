use tx_sure::client::SolanaClient;
use tx_sure::verify::verify_transaction;

const DEVNET_RPC: &str = "https://api.devnet.solana.com";
const MONITOR_WALLET: &str = "iLWwYn2o12vdHmfdC4N8WwjuWicH13aK77L7YtCm84F";
const SENDER_WALLET: &str = "CPY44bxSuBNYmLTfXr7jVasvCjebb3uFqUAJNfVJ615D";

#[tokio::test]
async fn test_detect_specific_transaction() {
    let client = SolanaClient::new(DEVNET_RPC);
    
    println!("\n🔍 Checking for transactions to: {}", MONITOR_WALLET);
    
    // Get signatures for the receiver
    match client.get_signatures_for_address(MONITOR_WALLET, 100).await {
        Ok(sigs) => {
            println!("✅ Found {} signatures for receiver", sigs.len());
            if !sigs.is_empty() {
                println!("📝 Most recent signature: {}", sigs[0]);
                
                // Fetch the most recent transaction
                match client.get_transaction(&sigs[0]).await {
                    Ok(tx) => {
                        println!("✅ Successfully fetched transaction");
                        
                        // Check if it's from your sender
                        let block_time = tx.get("blockTime").and_then(|v| v.as_i64());
                        println!("⏰ Block time: {:?}", block_time);
                    }
                    Err(e) => println!("❌ Error fetching transaction: {}", e),
                }
            }
        }
        Err(e) => println!("❌ Error fetching signatures: {}", e),
    }
    
    // Also try to find the specific transaction from sender to receiver
    println!("\n🔍 Searching for transaction from {} to {}", SENDER_WALLET, MONITOR_WALLET);
    
    // Get signatures for sender
    match client.get_signatures_for_address(SENDER_WALLET, 100).await {
        Ok(sigs) => {
            println!("✅ Found {} signatures for sender", sigs.len());
            
            for sig in sigs.iter().take(10) {
                match client.get_transaction(sig).await {
                    Ok(tx) => {
                        let transfers = tx_sure::verify::extract_transfers(&tx);
                        for transfer in transfers {
                            if transfer.to == MONITOR_WALLET {
                                println!("🎉 FOUND TRANSACTION!");
                                println!("   Signature: {}", sig);
                                println!("   Amount: {} lamports", transfer.lamports);
                                println!("   Success: {}", transfer.success);
                                return;
                            }
                        }
                    }
                    Err(_) => continue,
                }
            }
            println!("❌ No transaction found from {} to {}", SENDER_WALLET, MONITOR_WALLET);
        }
        Err(e) => println!("❌ Error fetching sender signatures: {}", e),
    }
}
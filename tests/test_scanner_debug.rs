use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::time::Duration;
use tx_sure::client::SolanaClient;
use tx_sure::scanner::TransactionScanner;

const DEVNET_RPC: &str = "https://api.devnet.solana.com";
const MONITOR_WALLET: &str = "iLWwYn2o12vdHmfdC4N8WwjuWicH13aK77L7YtCm84F";

#[tokio::test]
async fn test_scanner_debug() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║              TXSURE - SCANNER DEBUG MODE                      ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    println!("📡 Monitoring wallet: {}", MONITOR_WALLET);

    let client = SolanaClient::new(DEVNET_RPC);

    println!("\n🔍 Checking recent transactions for this wallet...");
    match client.get_signatures_for_address(MONITOR_WALLET, 10).await {
        Ok(sigs) => {
            println!("✅ Found {} recent signatures", sigs.len());
            for sig in &sigs {
                println!("   - {}...", &sig[..16]);
            }

            if !sigs.is_empty() {
                println!("\n📝 Fetching most recent transaction...");
                match client.get_transaction(&sigs[0]).await {
                    Ok(tx) => {
                        let transfers = tx_sure::core::verify::extract_transfers(&tx);
                        println!(
                            "   Found {} transfers in latest transaction",
                            transfers.len()
                        );
                        for transfer in &transfers {
                            println!("   From: {}...", &transfer.from[..8]);
                            println!("   To:   {}...", &transfer.to[..8]);
                            println!(
                                "   Amount: {} SOL",
                                transfer.lamports as f64 / 1_000_000_000.0
                            );
                        }
                        if transfers.is_empty() {
                            // Print raw JSON so we can see the actual structure
                            println!("   ⚠️  No transfers extracted. Raw tx snippet:");
                            if let Some(instructions) =
                                tx.pointer("/transaction/message/instructions")
                            {
                                println!(
                                    "   instructions: {}",
                                    &instructions.to_string()
                                        [..instructions.to_string().len().min(400)]
                                );
                            } else {
                                println!("   (no instructions field found)");
                            }
                        }
                    }
                    Err(e) => println!("   Error fetching tx: {}", e),
                }
            }
        }
        Err(e) => println!("❌ Error: {}", e),
    }

    println!("\n🔍 Starting live scanner for 120 seconds...");
    println!("💡 Send a transaction NOW to see it detected!\n");

    let scanner = Arc::new(TransactionScanner::new(client.clone(), MONITOR_WALLET));
    let tx_count = Arc::new(AtomicUsize::new(0));
    let tx_count_clone = Arc::clone(&tx_count);

    let scanner_clone = Arc::clone(&scanner);

    let _handle = tokio::spawn(async move {
        let _ = scanner_clone
            .start(move |tx_info| {
                let count = tx_count_clone.fetch_add(1, Ordering::SeqCst) + 1;
                println!("\n🎉 TRANSACTION #{} DETECTED!", count);
                println!("   Signature: {}...", &tx_info.signature[..16]);
                println!("   From: {}...", &tx_info.from[..8.min(tx_info.from.len())]);
                println!("   To:   {}...", &tx_info.to[..8.min(tx_info.to.len())]);
                println!(
                    "   Amount: {} SOL ({} lamports)",
                    tx_info.amount_sol, tx_info.amount_lamports
                );
                println!("   Success: {}", tx_info.success);
            })
            .await;
    });

    // 120 second countdown
    for second in 1..=120 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if second % 10 == 0 {
            let caught = tx_count.load(Ordering::SeqCst);
            println!(
                "⏳ {} seconds elapsed - {} transactions caught",
                second, caught
            );
        }
    }

    scanner.stop();
    tokio::time::sleep(Duration::from_secs(1)).await; // let spawn notice stop
    let final_count = tx_count.load(Ordering::SeqCst);

    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║                      SCAN RESULTS                            ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!("   📊 Total transactions detected: {}", final_count);

    if final_count > 0 {
        println!(
            "   ✅ SUCCESS! Scanner detected {} transaction(s)!",
            final_count
        );
    } else {
        println!("   ⚠️  No transactions detected.");
        println!("\n   Possible reasons:");
        println!("   1. No transactions were sent during the scan");
        println!("   2. Transaction is not a system transfer (e.g. token transfer)");
        println!("   3. Devnet RPC lag");
    }

    println!("\n✨ Test complete!\n");
}

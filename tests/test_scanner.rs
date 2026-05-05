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
async fn test_scanner_catches_multiple_transactions() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║          TXSURE - REAL-TIME TRANSACTION SCANNER              ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    println!("📡 Monitoring wallet: {}", MONITOR_WALLET);
    println!("⏰ Started at: {:?}", chrono::Local::now());
    println!("\n💡 INSTRUCTIONS:");
    println!("   1. Send SOL transactions to this wallet from any other wallet");
    println!("   2. The scanner will detect them in real-time");
    println!("   3. Scanner will run for 60 seconds or until 5 transactions are caught");
    println!("\n🔍 SCANNER ACTIVE - Waiting for transactions...\n");

    let client = SolanaClient::new(DEVNET_RPC);
    let scanner = Arc::new(TransactionScanner::new(client, MONITOR_WALLET));

    // Counters for detected transactions
    let tx_count = Arc::new(AtomicUsize::new(0));
    let tx_count_clone = Arc::clone(&tx_count);

    // Store detected transactions in a Vec
    let detected_txs = Arc::new(tokio::sync::Mutex::new(Vec::new()));
    let detected_txs_clone = Arc::clone(&detected_txs);

    // Clone scanner for the callback
    let scanner_for_callback = Arc::clone(&scanner);

    // Start scanning with a callback
    let _handle = tokio::spawn(async move {
        let result = scanner_for_callback
            .start(move |tx_info| {
                let count = tx_count_clone.fetch_add(1, Ordering::SeqCst) + 1;

                println!("\n═══════════════════════════════════════════════════════════");
                println!("🎉 TRANSACTION #{} DETECTED!", count);
                println!("═══════════════════════════════════════════════════════════");
                println!("   📝 Signature: {}", tx_info.signature);
                // Fix string concatenation
                let from_short = if tx_info.from.len() > 8 {
                    format!("{}...", &tx_info.from[..8])
                } else {
                    tx_info.from.clone()
                };
                let to_short = if tx_info.to.len() > 8 {
                    format!("{}...", &tx_info.to[..8])
                } else {
                    tx_info.to.clone()
                };
                println!("   👤 From: {}", from_short);
                println!("   👤 To: {}", to_short);
                println!(
                    "   💰 Amount: {} SOL ({} lamports)",
                    tx_info.amount_sol, tx_info.amount_lamports
                );
                println!("   ✅ Success: {}", tx_info.success);
                if let Some(block_time) = tx_info.block_time {
                    println!("   ⏰ Block Time: {}", block_time);
                }
                if let Some(fee) = tx_info.fee {
                    println!("   ⛽ Fee: {} lamports", fee);
                }
                println!("═══════════════════════════════════════════════════════════\n");

                // Store for verification
                let mut txs = detected_txs_clone.blocking_lock();
                txs.push(tx_info);
            })
            .await;

        result
    });

    // Run scanner for 60 seconds or until 5 transactions found
    let max_transactions = 5;
    let max_duration = 60; // seconds

    let start_time = std::time::Instant::now();

    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;

        let current_count = tx_count.load(Ordering::SeqCst);
        let elapsed = start_time.elapsed().as_secs();

        if current_count >= max_transactions {
            println!(
                "\n✅ Target reached! Caught {} transactions.",
                current_count
            );
            break;
        }

        if elapsed >= max_duration {
            println!(
                "\n⏰ Timeout reached! Caught {} transactions in {} seconds.",
                current_count, elapsed
            );
            break;
        }

        // Show heartbeat every 10 seconds
        if elapsed > 0 && elapsed % 10 == 0 {
            static mut LAST_HEARTBEAT: u64 = 0;
            unsafe {
                if LAST_HEARTBEAT != elapsed {
                    LAST_HEARTBEAT = elapsed;
                    println!(
                        "⏳ Still scanning... ({} transactions caught so far, {}s elapsed)",
                        current_count, elapsed
                    );
                }
            }
            tokio::time::sleep(Duration::from_secs(1)).await; // Avoid multiple prints
        }
    }

    // Stop the scanner
    scanner.stop();
    println!("\n🛑 Scanner stopped.");

    // Give the scanner thread time to clean up
    tokio::time::sleep(Duration::from_secs(1)).await;

    // Display summary
    let final_count = tx_count.load(Ordering::SeqCst);
    let detected = detected_txs.lock().await;

    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║                    SCAN SUMMARY                              ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!("   📊 Total transactions detected: {}", final_count);
    println!(
        "   ⏱️  Total scan time: {} seconds",
        start_time.elapsed().as_secs()
    );

    if !detected.is_empty() {
        println!("\n   📋 Transaction Details:");
        for (i, tx) in detected.iter().enumerate() {
            println!(
                "      {}. {} SOL - {}",
                i + 1,
                tx.amount_sol,
                &tx.signature[..16]
            );
        }
    }

    println!("\n✨ Test completed!\n");

    // Assert that we caught at least 1 transaction during the test
    assert!(
        final_count > 0,
        "No transactions were detected during the scan period"
    );
}

#[tokio::test]
async fn test_scanner_shows_continuous_stream() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║         TXSURE - CONTINUOUS TRANSACTION STREAM               ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    println!("📡 Monitoring wallet: {}", MONITOR_WALLET);
    println!("⏰ Started at: {:?}", chrono::Local::now());
    println!("\n💡 This test will run for 30 seconds and show ALL incoming transactions");
    println!("🔍 Press Ctrl+C to stop early, or wait for automatic timeout\n");
    println!("┌─────────────────────────────────────────────────────────────┐");
    println!("│                    LIVE TRANSACTION FEED                    │");
    println!("└─────────────────────────────────────────────────────────────┘\n");

    let client = SolanaClient::new(DEVNET_RPC);
    let scanner = Arc::new(TransactionScanner::new(client, MONITOR_WALLET));

    let tx_count = Arc::new(AtomicUsize::new(0));
    let tx_count_clone = Arc::clone(&tx_count);

    let scanner_clone = Arc::clone(&scanner);

    let _handle = tokio::spawn(async move {
        let result = scanner_clone
            .start(move |tx_info| {
                let count = tx_count_clone.fetch_add(1, Ordering::SeqCst) + 1;

                // Print in a compact format for continuous streaming
                let from_short = if tx_info.from.len() > 4 {
                    format!("{}...", &tx_info.from[..4])
                } else {
                    tx_info.from.clone()
                };
                let to_short = if tx_info.to.len() > 4 {
                    format!("{}...", &tx_info.to[..4])
                } else {
                    tx_info.to.clone()
                };

                println!(
                    "[{}] #{}: {} SOL from {} -> {}",
                    chrono::Local::now().format("%H:%M:%S"),
                    count,
                    tx_info.amount_sol,
                    from_short,
                    to_short
                );
            })
            .await;

        result
    });

    // Run for 30 seconds
    println!("⏳ Streaming transactions for 30 seconds...\n");
    tokio::time::sleep(Duration::from_secs(30)).await;

    scanner.stop();
    let final_count = tx_count.load(Ordering::SeqCst);

    println!("\n┌─────────────────────────────────────────────────────────────┐");
    println!("│                      STREAM ENDED                          │");
    println!("└─────────────────────────────────────────────────────────────┘");
    println!("📊 Total transactions received: {}", final_count);
    println!("\n✅ Test completed!\n");
}

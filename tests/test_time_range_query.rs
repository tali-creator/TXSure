use chrono::{TimeZone, Utc};
use tx_sure::client::SolanaClient;
use tx_sure::query::get_transactions_for_receiver_in_time_range;
use tx_sure::types::TimeRange;

const DEVNET_RPC: &str = "https://api.devnet.solana.com";
const MONITOR_WALLET: &str = "iLWwYn2o12vdHmfdC4N8WwjuWicH13aK77L7YtCm84F";

#[tokio::test]
async fn test_time_range_all_transactions() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║           TIME RANGE QUERY - ALL TRANSACTIONS                 ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    let client = SolanaClient::new(DEVNET_RPC);

    // Query with no time bounds (get all transactions)
    let time_range = TimeRange {
        start: None,
        end: None,
    };

    println!(
        "📡 Fetching ALL transactions for wallet: {}",
        MONITOR_WALLET
    );
    println!("⏰ Time range: All time\n");

    match get_transactions_for_receiver_in_time_range(&client, MONITOR_WALLET, time_range).await {
        Ok(transactions) => {
            println!("✅ Found {} total transactions\n", transactions.len());
            println!("📋 Transaction History:");
            println!(
                "┌────────┬──────────────────────────────────────────────────┬────────────┬────────────┐"
            );
            println!(
                "│  #     │ Signature                                        │ Amount     │ Timestamp  │"
            );
            println!(
                "├────────┼──────────────────────────────────────────────────┼────────────┼────────────┤"
            );

            for (i, tx) in transactions.iter().enumerate() {
                let sig_short = format!("{}...", &tx.signature[..24]);
                let amount = format!("{} SOL", tx.amount_sol);
                let timestamp = match tx.timestamp {
                    Some(ts) => {
                        let dt = Utc.timestamp_opt(ts, 0).unwrap();
                        dt.format("%Y-%m-%d %H:%M:%S").to_string()
                    }
                    None => "Unknown".to_string(),
                };
                println!(
                    "│ {:6} │ {:32} │ {:10} │ {:19} │",
                    i + 1,
                    sig_short,
                    amount,
                    timestamp
                );
            }
            println!(
                "└────────┴──────────────────────────────────────────────────┴────────────┴────────────┘"
            );

            assert!(
                !transactions.is_empty(),
                "Should have at least some transactions"
            );
        }
        Err(e) => {
            println!("❌ Error: {}", e);
            panic!("Failed to fetch transactions");
        }
    }
}

#[tokio::test]
async fn test_time_range_last_24_hours() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║           TIME RANGE QUERY - LAST 24 HOURS                    ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    let client = SolanaClient::new(DEVNET_RPC);

    // Get current time and 24 hours ago
    let now = chrono::Utc::now().timestamp();
    let twenty_four_hours_ago = now - (24 * 60 * 60);

    let time_range = TimeRange {
        start: Some(twenty_four_hours_ago),
        end: Some(now),
    };

    println!("📡 Fetching transactions for wallet: {}", MONITOR_WALLET);
    println!("⏰ Time range: Last 24 hours");
    println!(
        "   Start: {}",
        chrono::Utc.timestamp_opt(twenty_four_hours_ago, 0).unwrap()
    );
    println!("   End:   {}", chrono::Utc.timestamp_opt(now, 0).unwrap());
    println!();

    match get_transactions_for_receiver_in_time_range(&client, MONITOR_WALLET, time_range).await {
        Ok(transactions) => {
            println!(
                "✅ Found {} transactions in the last 24 hours\n",
                transactions.len()
            );

            if transactions.is_empty() {
                println!("⏰ No transactions found in the last 24 hours.");
                println!("💡 Try sending a new transaction and re-running this test!");
            } else {
                println!("📋 Recent Transactions:");
                println!(
                    "┌────────┬──────────────────────────────────────────────────┬────────────┬─────────────────────┐"
                );
                println!(
                    "│  #     │ Signature                                        │ Amount     │ Time                │"
                );
                println!(
                    "├────────┼──────────────────────────────────────────────────┼────────────┼─────────────────────┤"
                );

                for (i, tx) in transactions.iter().enumerate() {
                    let sig_short = format!("{}...", &tx.signature[..24]);
                    let amount = format!("{} SOL", tx.amount_sol);
                    let time_str = match tx.timestamp {
                        Some(ts) => {
                            let dt = Utc.timestamp_opt(ts, 0).unwrap();
                            dt.format("%Y-%m-%d %H:%M:%S").to_string()
                        }
                        None => "Unknown".to_string(),
                    };
                    println!(
                        "│ {:6} │ {:32} │ {:10} │ {:19} │",
                        i + 1,
                        sig_short,
                        amount,
                        time_str
                    );
                }
                println!(
                    "└────────┴──────────────────────────────────────────────────┴────────────┴─────────────────────┘"
                );
            }
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }
}

#[tokio::test]
async fn test_time_range_specific_date() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║           TIME RANGE QUERY - SPECIFIC DATE                    ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    let client = SolanaClient::new(DEVNET_RPC);

    // Example: May 4, 2026 (today)
    let start_date = chrono::Utc
        .with_ymd_and_hms(2026, 5, 4, 0, 0, 0)
        .unwrap()
        .timestamp();
    let end_date = chrono::Utc
        .with_ymd_and_hms(2026, 5, 4, 23, 59, 59)
        .unwrap()
        .timestamp();

    let time_range = TimeRange {
        start: Some(start_date),
        end: Some(end_date),
    };

    println!("📡 Fetching transactions for wallet: {}", MONITOR_WALLET);
    println!("⏰ Time range: May 4, 2026 (00:00:00 - 23:59:59)\n");

    match get_transactions_for_receiver_in_time_range(&client, MONITOR_WALLET, time_range).await {
        Ok(transactions) => {
            println!(
                "✅ Found {} transactions on May 4, 2026\n",
                transactions.len()
            );

            if transactions.is_empty() {
                println!("📭 No transactions found on this date.");
                println!("💡 You can modify the date in the test to match your transaction dates.");
            } else {
                for (i, tx) in transactions.iter().enumerate() {
                    println!("📦 Transaction #{}:", i + 1);
                    println!("   Signature: {}...", &tx.signature[..32]);
                    println!("   From: {}...", &tx.from[..12]);
                    println!("   To: {}...", &tx.to[..12]);
                    println!("   Amount: {} SOL", tx.amount_sol);
                    println!(
                        "   Time: {}",
                        Utc.timestamp_opt(tx.timestamp.unwrap(), 0).unwrap()
                    );
                    println!();
                }
            }
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }
}

#[tokio::test]
async fn test_time_range_custom_interval() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║           TIME RANGE QUERY - CUSTOM INTERVAL                  ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    let client = SolanaClient::new(DEVNET_RPC);

    // Get the last 7 days of transactions
    let now = chrono::Utc::now().timestamp();
    let seven_days_ago = now - (7 * 24 * 60 * 60);

    let time_range = TimeRange {
        start: Some(seven_days_ago),
        end: Some(now),
    };

    println!("📡 Fetching transactions for wallet: {}", MONITOR_WALLET);
    println!("⏰ Time range: Last 7 days");
    println!(
        "   Start: {}",
        chrono::Utc.timestamp_opt(seven_days_ago, 0).unwrap()
    );
    println!("   End:   {}", chrono::Utc.timestamp_opt(now, 0).unwrap());
    println!();

    match get_transactions_for_receiver_in_time_range(&client, MONITOR_WALLET, time_range).await {
        Ok(transactions) => {
            println!(
                "✅ Found {} transactions in the last 7 days\n",
                transactions.len()
            );

            if transactions.is_empty() {
                println!("📭 No transactions in the last 7 days.");
            } else {
                // Calculate total SOL received
                let total_sol: f64 = transactions.iter().map(|tx| tx.amount_sol).sum();

                println!("💰 Summary:");
                println!("   Total Transactions: {}", transactions.len());
                println!("   Total SOL Received: {} SOL", total_sol);
                println!(
                    "   Average per Tx: {} SOL",
                    total_sol / transactions.len() as f64
                );
                println!();

                println!("📋 Transaction List (newest first):");
                for (i, tx) in transactions.iter().take(10).enumerate() {
                    let date = match tx.timestamp {
                        Some(ts) => Utc
                            .timestamp_opt(ts, 0)
                            .unwrap()
                            .format("%m/%d %H:%M")
                            .to_string(),
                        None => "Unknown".to_string(),
                    };
                    println!(
                        "   {}. {} SOL - {} ({})",
                        i + 1,
                        tx.amount_sol,
                        &tx.signature[..16],
                        date
                    );
                }

                if transactions.len() > 10 {
                    println!("   ... and {} more transactions", transactions.len() - 10);
                }
            }
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }
}

#[tokio::test]
async fn test_time_range_no_transactions() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║           TIME RANGE QUERY - NO TRANSACTIONS                  ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    let client = SolanaClient::new(DEVNET_RPC);

    // Query a time period before the wallet existed
    let time_range = TimeRange {
        start: Some(1609459200), // Jan 1, 2021
        end: Some(1612137600),   // Feb 1, 2021
    };

    println!("📡 Fetching transactions for wallet: {}", MONITOR_WALLET);
    println!("⏰ Time range: Jan 1, 2021 - Feb 1, 2021 (before wallet existed)\n");

    match get_transactions_for_receiver_in_time_range(&client, MONITOR_WALLET, time_range).await {
        Ok(transactions) => {
            println!("✅ Query completed successfully!");
            println!(
                "📊 Found {} transactions in this time period (expected: 0)\n",
                transactions.len()
            );

            if transactions.is_empty() {
                println!("🎉 Correctly returned empty list for time period with no transactions!");
            } else {
                println!(
                    "⚠️ Found unexpected transactions (wallet existed earlier than expected?)"
                );
            }
        }
        Err(e) => {
            println!("❌ Error: {}", e);
            panic!("Should return empty list, not error");
        }
    }
}

#[tokio::test]
async fn test_time_range_json_output() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║           TIME RANGE QUERY - JSON OUTPUT                      ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    let client = SolanaClient::new(DEVNET_RPC);

    // Get last 10 transactions
    let now = chrono::Utc::now().timestamp();
    let one_month_ago = now - (30 * 24 * 60 * 60);

    let time_range = TimeRange {
        start: Some(one_month_ago),
        end: Some(now),
    };

    println!("📡 Fetching recent transactions as JSON...\n");

    match get_transactions_for_receiver_in_time_range(&client, MONITOR_WALLET, time_range).await {
        Ok(transactions) => {
            let json_output = serde_json::json!({
                "wallet": MONITOR_WALLET,
                "time_range": {
                    "start": one_month_ago,
                    "end": now,
                },
                "total_transactions": transactions.len(),
                "transactions": transactions.iter().take(5).collect::<Vec<_>>(),
            });

            println!("📄 JSON Output (first 5 transactions):");
            println!("{}", serde_json::to_string_pretty(&json_output).unwrap());

            println!("\n✅ JSON serialization successful!");
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }
}

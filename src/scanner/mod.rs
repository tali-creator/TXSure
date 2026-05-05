use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::Mutex;
use tokio::time::{Duration, sleep};

use crate::client::SolanaClient;
use crate::core::extract_transfers;
use crate::error::TxSureError;
use crate::types::TransactionInfo;

const LAMPORTS_PER_SOL: f64 = 1_000_000_000.0;

pub struct TransactionScanner {
    client: SolanaClient,
    wallet: String,
    last_signature: Arc<Mutex<Option<String>>>,
    running: Arc<AtomicBool>,
}

impl TransactionScanner {
    pub fn new(client: SolanaClient, wallet: &str) -> Self {
        Self {
            client,
            wallet: wallet.to_string(),
            last_signature: Arc::new(Mutex::new(None)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    async fn fetch_transaction_with_retry(
        &self,
        signature: &str,
        max_retries: u32,
        retry_delay_secs: u64,
    ) -> Result<serde_json::Value, TxSureError> {
        for attempt in 0..max_retries {
            match self.client.get_transaction(signature).await {
                Ok(tx) => return Ok(tx),
                Err(TxSureError::TransactionNotFound) if attempt < max_retries - 1 => {
                    eprintln!(
                        "[scanner] tx not ready yet, retry {}: {}",
                        attempt + 1,
                        signature
                    );
                    sleep(Duration::from_secs(retry_delay_secs)).await;
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
        Err(TxSureError::TransactionNotFound)
    }

    pub async fn start<F>(&self, on_transaction: F) -> Result<(), TxSureError>
    where
        F: Fn(TransactionInfo) + Send + Sync + 'static,
    {
        self.running.store(true, Ordering::SeqCst);

        let running = Arc::clone(&self.running);
        let last_sig_arc = Arc::clone(&self.last_signature);
        let client = self.client.clone();
        let wallet = self.wallet.clone();
        let scanner_self = self.clone();

        // Anchor synchronously before spawning
        match client.get_signatures_for_address(&wallet, 1).await {
            Ok(sigs) if !sigs.is_empty() => {
                let mut last = last_sig_arc.lock().await;
                *last = Some(sigs[0].clone());
                eprintln!("[scanner] anchored at: {}...", &sigs[0][..16]);
            }
            Ok(_) => {
                eprintln!("[scanner] wallet has no transactions yet");
            }
            Err(e) => {
                eprintln!("[scanner] anchor fetch failed: {}", e);
            }
        }

        tokio::spawn(async move {
            while running.load(Ordering::SeqCst) {
                sleep(Duration::from_secs(3)).await;

                let signatures = match client.get_signatures_for_address(&wallet, 20).await {
                    Ok(s) => s,
                    Err(e) if e.is_retryable() => {
                        eprintln!("[scanner] retryable error, backing off: {}", e);
                        sleep(Duration::from_secs(5)).await;
                        continue;
                    }
                    Err(e) => {
                        eprintln!("[scanner] fatal error, stopping: {}", e);
                        break;
                    }
                };

                if signatures.is_empty() {
                    continue;
                }

                let mut last = last_sig_arc.lock().await;

                let new_signatures: Vec<String> = match last.as_ref() {
                    Some(anchor) => signatures
                        .iter()
                        .take_while(|s| *s != anchor)
                        .cloned()
                        .collect(),
                    None => {
                        *last = Some(signatures[0].clone());
                        continue;
                    }
                };

                if new_signatures.is_empty() {
                    continue;
                }

                eprintln!("[scanner] found {} new signature(s)", new_signatures.len());

                // Advance anchor
                *last = Some(signatures[0].clone());
                drop(last);

                // Process oldest-first
                for sig in new_signatures.into_iter().rev() {
                    eprintln!("[scanner] processing: {}...", &sig[..16]);

                    // Try to fetch with retries
                    let tx = match scanner_self.fetch_transaction_with_retry(&sig, 5, 2).await {
                        Ok(tx) => tx,
                        Err(e) => {
                            eprintln!("[scanner] failed to fetch tx after retries: {}", e);
                            continue;
                        }
                    };

                    let block_time = tx.get("blockTime").and_then(|v| v.as_i64());
                    let slot = tx.get("slot").and_then(|v| v.as_u64());
                    let fee = tx.pointer("/meta/fee").and_then(|v| v.as_u64());

                    let transfers = extract_transfers(&tx);

                    if transfers.is_empty() {
                        eprintln!("[scanner] no transfers found in tx, skipping");
                        continue;
                    }

                    for transfer in transfers {
                        eprintln!(
                            "[scanner] ✅ DETECTED: {} -> {} @ {} SOL",
                            &transfer.from[..8.min(transfer.from.len())],
                            &transfer.to[..8.min(transfer.to.len())],
                            transfer.lamports as f64 / LAMPORTS_PER_SOL
                        );

                        on_transaction(TransactionInfo {
                            signature: sig.clone(),
                            from: transfer.from,
                            to: transfer.to,
                            amount_lamports: transfer.lamports,
                            amount_sol: transfer.lamports as f64 / LAMPORTS_PER_SOL,
                            success: transfer.success,
                            timestamp: block_time,
                            block_time: block_time.map(|t| t as u64),
                            slot,
                            fee,
                        });
                    }
                }
            }

            eprintln!("[scanner] stopped");
        });

        Ok(())
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
}

impl Clone for TransactionScanner {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            wallet: self.wallet.clone(),
            last_signature: Arc::clone(&self.last_signature),
            running: Arc::clone(&self.running),
        }
    }
}

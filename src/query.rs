use crate::client::SolanaClient;
use crate::error::TxSureError;
use crate::types::{TimeRange, TransactionInfo};
use crate::verify::extract_transfers;

const LAMPORTS_PER_SOL: f64 = 1_000_000_000.0;

// Returns only incoming transactions for receiver within the given time range
pub async fn get_transactions_for_receiver_in_time_range(
    client: &SolanaClient,
    receiver: &str,
    time_range: TimeRange,
) -> Result<Vec<TransactionInfo>, TxSureError> {
    let sig_objects = client
        .get_signatures_for_address_with_time_range(receiver, &time_range)
        .await?;

    let mut results: Vec<TransactionInfo> = Vec::new();

    for sig_obj in sig_objects {
        let signature = match sig_obj.get("signature").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => continue,
        };

        let block_time = sig_obj.get("blockTime").and_then(|v| v.as_i64());
        let slot = sig_obj.get("slot").and_then(|v| v.as_u64());

        let tx = match client.get_transaction(&signature).await {
            Ok(t) => t,
            Err(TxSureError::TransactionNotFound) => continue,
            Err(e) => return Err(e),
        };

        let fee = tx.pointer("/meta/fee").and_then(|v| v.as_u64());
        let transfers = extract_transfers(&tx);

        for transfer in transfers {
            // Only incoming — skip if this wallet is not the destination
            if transfer.to != receiver {
                continue;
            }

            results.push(TransactionInfo {
                signature: signature.clone(),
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

    // Newest first
    results.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    Ok(results)
}

// Returns both incoming and outgoing transactions for a wallet
pub async fn get_latest_transactions_for_wallet(
    client: &SolanaClient,
    wallet: &str,
    limit: usize,
) -> Result<Vec<TransactionInfo>, TxSureError> {
    let signatures = client.get_signatures_for_address(wallet, limit).await?;
    let mut results: Vec<TransactionInfo> = Vec::new();

    for signature in signatures {
        let tx = match client.get_transaction(&signature).await {
            Ok(t) => t,
            Err(TxSureError::TransactionNotFound) => continue,
            Err(e) => return Err(e),
        };

        let block_time = tx.get("blockTime").and_then(|v| v.as_i64());
        let slot = tx.get("slot").and_then(|v| v.as_u64());
        let fee = tx.pointer("/meta/fee").and_then(|v| v.as_u64());

        let transfers = extract_transfers(&tx);

        for transfer in transfers {
            results.push(TransactionInfo {
                signature: signature.clone(),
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

    Ok(results)
}
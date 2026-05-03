use crate::client::SolanaClient;
use crate::error::TxSureError;
use crate::types::TransactionDetails;
use serde_json::Value;

// Simple struct for internal use during extraction
pub struct ExtractedTransfer {
    pub from: String,
    pub to: String,
    pub lamports: u64,
    pub success: bool,
}

pub fn extract_transfers(tx: &Value) -> Vec<ExtractedTransfer> {
    let mut transfers = Vec::new();

    let success = tx
        .pointer("/meta/err")
        .map(|e| e.is_null())
        .unwrap_or(false);

    let instructions = tx
        .pointer("/transaction/message/instructions")
        .and_then(|v| v.as_array());

    let instructions = match instructions {
        Some(i) => i,
        None => return transfers,
    };

    for instruction in instructions {
        let program = instruction.get("program").and_then(|p| p.as_str());

        let instruction_type = instruction.pointer("/parsed/type").and_then(|t| t.as_str());

        if program != Some("system") || instruction_type != Some("transfer") {
            continue;
        }

        let from = match instruction
            .pointer("/parsed/info/source")
            .and_then(|v| v.as_str())
        {
            Some(v) => v.to_string(),
            None => continue,
        };

        let to = match instruction
            .pointer("/parsed/info/destination")
            .and_then(|v| v.as_str())
        {
            Some(v) => v.to_string(),
            None => continue,
        };

        let lamports = match instruction
            .pointer("/parsed/info/lamports")
            .and_then(|v| v.as_u64())
        {
            Some(v) => v,
            None => continue,
        };

        transfers.push(ExtractedTransfer {
            from,
            to,
            lamports,
            success,
        });
    }

    transfers
}

pub async fn verify_transaction(
    client: &SolanaClient,
    from: &str,
    to: &str,
    amount: u64,
) -> Result<Option<TransactionDetails>, TxSureError> {
    let signatures = client.get_signatures_for_address(to, 20).await?;

    for signature in signatures {
        let tx = client.get_transaction(&signature).await?;
        let transfers = extract_transfers(&tx);

        for transfer in transfers {
            if transfer.from == from
                && transfer.to == to
                && transfer.lamports == amount
                && transfer.success
            {
                // Extract additional transaction details
                let block_time = tx.get("blockTime").and_then(|v| v.as_u64());
                let slot = tx.get("slot").and_then(|v| v.as_u64());

                let fee = tx.pointer("/meta/fee").and_then(|v| v.as_u64());

                let status = if transfer.success {
                    "confirmed"
                } else {
                    "failed"
                }
                .to_string();

                let timestamp = block_time.map(|bt| bt as i64);

                let details = TransactionDetails {
                    signature: signature.clone(),
                    from: transfer.from,
                    to: transfer.to,
                    amount_lamports: transfer.lamports,
                    amount_sol: transfer.lamports as f64 / 1_000_000_000.0,
                    success: transfer.success,
                    timestamp,
                    block_time,
                    slot,
                    fee,
                    status,
                };

                return Ok(Some(details));
            }
        }
    }

    Ok(None)
}

use serde_json::Value;
use crate::types::Transfer;
use crate::client::SolanaClient;

pub fn extract_transfers(tx: &Value) -> Vec<Transfer> {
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
        let program = instruction
            .get("program")
            .and_then(|p| p.as_str());

        let instruction_type = instruction
            .pointer("/parsed/type")
            .and_then(|t| t.as_str());

        // ✅ Only proceed if valid system transfer
        if program != Some("system") || instruction_type != Some("transfer") {
            continue;
        }

        let from = match instruction
            .pointer("/parsed/info/source")
            .and_then(|v| v.as_str())
        {
            Some(v) => v.to_string(),
            None => continue, // ✅ skip invalid
        };

        let to = match instruction
            .pointer("/parsed/info/destination")
            .and_then(|v| v.as_str())
        {
            Some(v) => v.to_string(),
            None => continue, // ✅ skip invalid
        };

        let lamports = match instruction
            .pointer("/parsed/info/lamports")
            .and_then(|v| v.as_u64())
        {
            Some(v) => v,
            None => continue, // ✅ skip invalid
        };

        transfers.push(Transfer {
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
) -> Result<bool, String> {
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
                return Ok(true);
            }
        }
    }

    Ok(false)
}
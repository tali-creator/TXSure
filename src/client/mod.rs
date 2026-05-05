use crate::error::TxSureError;
use crate::types::TimeRange;
use reqwest::Client;
use serde_json::{Value, json};

#[derive(Clone)]
pub struct SolanaClient {
    rpc_url: String,
    http_client: Client,
}

impl SolanaClient {
    pub fn new(rpc_url: &str) -> Self {
        Self {
            rpc_url: rpc_url.to_string(),
            http_client: Client::new(),
        }
    }

    pub async fn rpc_call(&self, method: &str, params: Value) -> Result<Value, TxSureError> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params,
        });

        let response = self
            .http_client
            .post(&self.rpc_url)
            .json(&body)
            .send()
            .await
            .map_err(|e| TxSureError::from(e))?;

        if !response.status().is_success() {
            return Err(TxSureError::HttpStatusError(response.status().as_u16()));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| TxSureError::JsonParseError(e.to_string()))?;

        if let Some(error) = json.get("error") {
            return Err(TxSureError::RpcError(error.to_string()));
        }

        json.get("result")
            .cloned()
            .ok_or(TxSureError::MissingResultField)
    }

    // Existing function — unchanged
    pub async fn get_signatures_for_address(
        &self,
        address: &str,
        limit: usize,
    ) -> Result<Vec<String>, TxSureError> {
        let params = json!([
            address,
            {
                "limit": limit,
                "commitment": "confirmed"
            }
        ]);

        let result = self.rpc_call("getSignaturesForAddress", params).await?;

        let signatures = result
            .as_array()
            .ok_or_else(|| {
                TxSureError::InvalidTransactionFormat(
                    "Expected an array of signature objects".to_string(),
                )
            })?
            .iter()
            .filter_map(|entry| entry.get("signature")?.as_str().map(|s| s.to_string()))
            .collect();

        Ok(signatures)
    }

    // Existing function — unchanged
    pub async fn get_transaction(&self, signature: &str) -> Result<Value, TxSureError> {
        let params = json!([
            signature,
            {
                "encoding": "jsonParsed",
                "maxSupportedTransactionVersion": 0
            }
        ]);

        let result = self.rpc_call("getTransaction", params).await?;

        if result.is_null() {
            return Err(TxSureError::TransactionNotFound);
        }

        Ok(result)
    }

    // New: fetch full signature objects with optional pagination cursor
    pub async fn get_signatures_for_address_with_before(
        &self,
        address: &str,
        before: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Value>, TxSureError> {
        let mut config = json!({
            "limit": limit,
            "commitment": "confirmed"
        });

        if let Some(before_sig) = before {
            config["before"] = json!(before_sig);
        }

        let params = json!([address, config]);
        let result = self.rpc_call("getSignaturesForAddress", params).await?;

        let signatures = result
            .as_array()
            .ok_or_else(|| {
                TxSureError::InvalidTransactionFormat(
                    "Expected an array of signature objects".to_string(),
                )
            })?
            .to_vec();

        Ok(signatures)
    }

    // New: fetch and filter signatures by blockTime within a TimeRange
    pub async fn get_signatures_for_address_with_time_range(
        &self,
        address: &str,
        time_range: &TimeRange,
    ) -> Result<Vec<Value>, TxSureError> {
        let mut all_signatures: Vec<Value> = Vec::new();
        let mut before: Option<String> = None;

        loop {
            let batch = self
                .get_signatures_for_address_with_before(address, before.as_deref(), 100)
                .await?;

            if batch.is_empty() {
                break;
            }

            let mut reached_before_start = false;

            for sig_obj in &batch {
                let block_time = sig_obj.get("blockTime").and_then(|v| v.as_i64());

                // Stop paginating once we go older than start
                if let (Some(start), Some(bt)) = (time_range.start, block_time) {
                    if bt < start {
                        reached_before_start = true;
                        break;
                    }
                }

                // Skip entries newer than end
                if let (Some(end), Some(bt)) = (time_range.end, block_time) {
                    if bt > end {
                        continue;
                    }
                }

                all_signatures.push(sig_obj.clone());
            }

            if reached_before_start || batch.len() < 100 {
                break;
            }

            // Move cursor to last signature in batch
            before = batch
                .last()
                .and_then(|s| s.get("signature"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
        }

        Ok(all_signatures)
    }
}

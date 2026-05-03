use reqwest::Client;
use serde_json::{json, Value};

pub struct SolanaClient {
    rpc_url: String,
    http_client: Client,
}

impl SolanaClient {
    /// Creates a new SolanaClient instance with the given RPC URL.
    pub fn new(rpc_url: &str) -> Self {
        Self {
            rpc_url: rpc_url.to_string(),
            http_client: Client::new(),
        }
    }

    /// Generic JSON-RPC caller. Sends a POST request to the RPC URL with the given method and params.
    pub async fn rpc_call(
        &self,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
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
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        // Check HTTP status
        if !response.status().is_success() {
            return Err(format!("HTTP error: {}", response.status()));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response JSON: {}", e))?;

        if let Some(error) = json.get("error") {
            return Err(format!("RPC error: {}", error));
        }

        json.get("result")
            .cloned()
            .ok_or_else(|| "Missing 'result' field in RPC response".to_string())
    }

    /// Returns a list of recent transaction signatures for the given wallet address.
    pub async fn get_signatures_for_address(
        &self,
        address: &str,
        limit: usize,
    ) -> Result<Vec<String>, String> {
        let params = json!([
            address,
            {
                "limit": limit,
                "commitment": "confirmed" // Add commitment
            }
        ]);

        let result = self.rpc_call("getSignaturesForAddress", params).await?;

        let signatures = result
            .as_array()
            .ok_or_else(|| "Expected an array of signature objects".to_string())?
            .iter()
            .filter_map(|entry| {
                entry.get("signature")?.as_str().map(|s| s.to_string())
            })
            .collect();

        Ok(signatures)
    }

    /// Fetches full transaction details for the given signature.
    pub async fn get_transaction(
        &self,
        signature: &str,
    ) -> Result<Value, String> {
        let params = json!([
            signature,
            {
                "encoding": "jsonParsed",
                "maxSupportedTransactionVersion": 0
            }
        ]);

        let result = self.rpc_call("getTransaction", params).await?;

        // Handle null transaction
        if result.is_null() {
            return Err("Transaction not found or not confirmed".to_string());
        }

        Ok(result)
    }
}
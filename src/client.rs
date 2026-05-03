use crate::error::TxSureError;
use reqwest::Client;
use serde_json::{Value, json};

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
}

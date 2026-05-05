# TXSure

A Rust-powered SDK and CLI tool that lets developers verify, query, and monitor Solana payments with simple function calls. Say goodbye to manual RPC parsing, missing metadata, and boilerplate code!

## Features Achieved

### 1. Simple, Reliable Transaction Verification
Gone are the days of manually querying RPC endpoints and digging through nested JSON arrays. **TXSure** simplifies payment confirmation into lightweight, single-function abstractions:
- **`verify_transaction`**: Instantly scrub an address's history to find a successfully settled transfer matching a specific `from` address, `to` address, and `amount`.
- **`wait_for_transaction`**: Continuously poll the blockchain with a configurable timeout to await incoming payments, making it perfect for e-commerce checkouts and real-time payment gateways on Solana.

### 2. Time-Range Transaction Queries
Query all incoming transactions to a wallet within specific time windows:
- **`get_transactions_for_receiver_in_time_range`**: Fetch all transactions received by a wallet between custom start and end timestamps.
- **`get_latest_transactions_for_wallet`**: Quickly retrieve the most recent N transactions (incoming + outgoing) for any wallet.

### 3. Real-Time Transaction Scanner
Monitor wallets live with automatic detection:
- **`TransactionScanner`**: Continuously polls for new transactions and fires callbacks the moment they're detected.
- **Smart retry logic**: Handles Devnet RPC latency by retrying unconfirmed transactions.
- **Non-invasive**: Tracks last seen signature to avoid duplicate notifications.

### 4. Comprehensive Metadata Extraction
When a transaction is caught, TXSure doesn't just return a boolean. It returns a richly populated `TransactionInfo` or `TransactionDetails` struct containing:
- **Amount mapping**: Provided in both SOL and Lamports natively.
- **Network confirmations**: Access to the `signature`, `slot`, and exact `block_time`.
- **Fee tracing**: Extracts the transaction computational `fee` correctly.
- **Status check**: Guarantees the transaction was explicitly marked `success` by the network.

### 5. Pipeline-Ready JSON Output
The CLI natively supports a `--json` flag to cleanly format the standard output into parsable JSON objects. This allows any backend (Node.js, Python, Go) or frontend to seamlessly spawn TXSure and consume verified payment data without text wrangling.

### 6. Robust Error Handling 
Custom error types (`TxSureError`) precisely document HTTP status failures, transient network timeouts, un-parseable JSON payloads, and invalid transaction formats. Transient errors are automatically recognized to gracefully continue polling during `wait_for_transaction` and scanning operations rather than panicking.

### 7. Heavily Tested Codebase
We've fortified TXSure with an extensive testing suite:
- **Unit Tests:** For meticulously validating edge cases in payload parsing (ignoring non-system programs, missing fields, multiple transfers).
- **Integration Tests:** Connects actively against Solana Devnet to prove transaction history fetching, signature fetching, invalid RPC rejections, and invalid address formatting.
- **Scanner Tests:** Real-time detection verified with live transactions (17+ transactions caught in 24-hour test).
- **Time-Range Tests:** Validates date filtering, custom intervals, and empty result handling.

## Usage Example (CLI)

**Verify a past transfer:**
```
txsure verify --from <SENDER> --to <RECEIVER> --amount 1000000000
```
## Wait for a future transfer (Timeout after 60s): ##
```
txsure wait --from <SENDER> --to <RECEIVER> --amount 1000000000 --timeout 60
```
## JSON Output Format for Tooling: ##
```
txsure verify --from <SENDER> --to <RECEIVER> --amount 1000000000 --json
```
## Custom RPC Endpoint: ##
```
txsure wait --from <SENDER> --to <RECEIVER> --amount 1000000000 --rpc-url https://api.mainnet-beta.solana.com
```
### Using as an SDK ###

## Verify a Transaction ##
```
use tx_sure::client::SolanaClient;
use tx_sure::verify::verify_transaction;

#[tokio::main]
async fn main() {
    let client = SolanaClient::new("https://api.devnet.solana.com");
    
    match verify_transaction(&client, "SENDER", "RECEIVER", 1_000_000_000).await {
        Ok(Some(details)) => println!("Found: {} SOL at {}", details.amount_sol, details.signature),
        Ok(None) => println!("No matching transaction found"),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```
## Wait for a Payment ##

```
use tx_sure::wait::wait_for_transaction;

let details = wait_for_transaction(&client, "SENDER", "RECEIVER", 1_000_000_000, 60).await?;
println!("Received {} SOL at block {}", details.amount_sol, details.slot.unwrap());
```
## Query Transactions by Time Range ##
```
use tx_sure::query::get_transactions_for_receiver_in_time_range;
use tx_sure::types::TimeRange;

let time_range = TimeRange {
    start: Some(1700000000),  // Unix timestamp
    end: Some(1700100000),
};

let transactions = get_transactions_for_receiver_in_time_range(
    &client, 
    "RECEIVER_WALLET", 
    time_range
).await?;

for tx in transactions {
    println!("{} SOL from {} at {:?}", tx.amount_sol, tx.from, tx.timestamp);
}
```

### Real-Time Transaction Scanner ###
```
use tx_sure::scanner::TransactionScanner;
use std::sync::Arc;

let scanner = Arc::new(TransactionScanner::new(client, "WALLET_TO_MONITOR"));

scanner.start(|tx_info| {
    println!("🔥 New transaction detected!");
    println!("   Amount: {} SOL", tx_info.amount_sol);
    println!("   From: {}", tx_info.from);
    println!("   Signature: {}", tx_info.signature);
}).await?;

// Later: scanner.stop();
```

### Transaction Details Returned ###
```
{
  "signature": "5pVRjrvc1nTXsE1ybbCjV5uQdDY4po7atPFRxnY57f92w...",
  "from": "CPY44bxSuBNYmLTfXr7jVasvCjebb3uFqUAJNfVJ615D",
  "to": "iLWwYn2o12vdHmfdC4N8WwjuWicH13aK77L7YtCm84F",
  "amount_lamports": 1000000000,
  "amount_sol": 1.0,
  "success": true,
  "timestamp": 1734567890,
  "block_time": 1734567890,
  "slot": 123456789,
  "fee": 5000,
  "status": "confirmed"
}
```

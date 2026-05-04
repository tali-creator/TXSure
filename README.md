# TXSure

A Rust-powered SDK and CLI tool that lets developers verify and await Solana payments with a single function call. Say goodbye to manual RPC parsing, missing metadata, and boilerplate code!

## Features Achieved

### 1. Simple, Reliable Transaction Verification
Gone are the days of manually querying RPC endpoints and digging through nested JSON arrays. **TXSure** simplifies payment confirmation into lightweight, single-function abstractions:
- **`verify_transaction`**: Instantly scrub an address's history to find a successfully settled transfer matching a specific `from` address, `to` address, and `amount`.
- **`wait_for_transaction`**: Continuously poll the blockchain with a configurable timeout to await incoming payments, making it perfect for e-commerce checkouts and real-time payment gateways on Solana.

### 2. Comprehensive Metadata Extraction
When a transaction is caught, TXSure doesn't just return a boolean. It returns a richly populated `TransactionDetails` struct containing:
- **Amount mapping**: Provided in both SOL and Lamports natively.
- **Network confirmations**: Access to the `signature`, `slot`, and exact `block_time`.
- **Fee tracing**: Extracts the transaction computational `fee` correctly.
- **Status check**: Guarantees the transaction was explicitly marked `success` by the network.

### 3. Pipeline-Ready JSON Output
The CLI natively supports a `--json` flag to cleanly format the standard output into parsable JSON objects. This allows any backend (Node.js, Python, Go) or frontend to seamlessly spawn TXSure and consume verified payment data without text wrangling.

### 4. Robust Error Handling 
Custom error types (`TxSureError`) precisely document HTTP status failures, transient network timeouts, un-parseable JSON payloads, and invalid transaction formats. Transient errors are automatically recognized to gracefully continue polling during `wait_for_transaction` rather than panicking.

### 5. Heavily Tested Codebase
We've fortified TXSure with an extensive testing suite:
- **Unit Tests:** For meticulously validating edge cases in payload parsing (ignoring non-system programs, missing fields, multiple transfers).
- **Integration Tests:** Connects actively against Solana Devnet to prove transaction history fetching, signature fetching, invalid RPC rejections, and invalid address formatting. 

##  Usage Example (CLI)

**Verify a past transfer:**
```bash
cargo run -- verify --from <SENDER> --to <RECEIVER> 1000000000
```

**Wait for a future transfer (Timeout after 60s):**
```bash
cargo run -- wait --from <SENDER> --to <RECEIVER> 1000000000 --timeout 60
```

**JSON Output Format for Tooling:**
```bash
cargo run -- verify --from <SENDER> --to <RECEIVER> 1000000000 --json
```

##  Using as an SDK

```rust
use tx_sure::client::SolanaClient;
use tx_sure::wait::wait_for_transaction;

#[tokio::main]
async fn main() {
    let client = SolanaClient::new("https://api.devnet.solana.com");
    
    // Will poll natively until a 1 SOL transfer settles!
    let details = wait_for_transaction(&client, "SENDER_PUBKEY", "RECEIVER_PUBKEY", 1_000_000_000, 60).await;
}
```

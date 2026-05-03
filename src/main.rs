mod cli;

use crate::cli::{Command, parse_args};
use tx_sure::client::SolanaClient;
use tx_sure::verify::verify_transaction;
use tx_sure::wait::wait_for_transaction;

#[tokio::main]
async fn main() {
    let rpc_url = "https://api.devnet.solana.com";
    let client = SolanaClient::new(rpc_url);

    let args = parse_args();

    match args.command {
        Command::Verify { from, to, amount } => {
            match verify_transaction(&client, &from, &to, amount).await {
                Ok(true) => println!(" Transaction verified."),
                Ok(false) => println!(" No matching transaction found."),
                Err(e) => eprintln!("Error: {}", e),
            }
        }

        Command::Wait {
            from,
            to,
            amount,
            timeout,
        } => {
            println!(" Waiting for transaction (timeout: {}s)...", timeout);
            match wait_for_transaction(&client, &from, &to, amount, timeout).await {
                Ok(true) => println!(" Transaction confirmed."),
                Ok(false) => println!(" Timed out. Transaction not found."),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
    }
}

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "txsure", about = "Solana transaction verifier")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Verify {
        #[arg(long)]
        from: String,

        #[arg(long)]
        to: String,

        #[arg(long)]
        amount: u64,
    },
    Wait {
        #[arg(long)]
        from: String,

        #[arg(long)]
        to: String,

        #[arg(long)]
        amount: u64,

        #[arg(long, default_value_t = 60)]
        timeout: u64,
    },
}

pub fn parse_args() -> Cli {
    Cli::parse()
}
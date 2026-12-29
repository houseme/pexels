//! Command-line interface for the Pexels API.
mod api;
mod cli;

use clap::Parser;
use cli::Cli;
use pexels_api::{PexelsClient, PexelsError};

fn main() -> Result<(), PexelsError> {
    let args = Cli::parse();
    dotenvy::dotenv().ok();
    let client = PexelsClient::new(std::env::var("PEXELS_API_KEY")?);
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(api::run(
        &client,
        args.command,
        std::io::stdout(),
    ))
}

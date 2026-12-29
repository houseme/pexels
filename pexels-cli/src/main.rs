//! Command-line interface for the Pexels API.
mod api;
mod cli;

use clap::Parser;
use cli::Cli;
use pexels_api::{PexelsClient, PexelsError};

#[tokio::main]
async fn main() -> Result<(), PexelsError> {
    let args = Cli::parse();
    dotenvy::dotenv().ok();
    let client = PexelsClient::new(std::env::var("PEXELS_API_KEY")?);
    api::run(&client, args.command).await
}

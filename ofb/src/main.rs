use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
    let cli = ofb::cli::Cli::parse();
    ofb::cli::run(cli)
}

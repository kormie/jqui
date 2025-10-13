use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use tracing_subscriber;

mod app;
mod config;
mod error;
mod jq;
mod json;
mod query;
mod ui;

use app::App;

#[derive(Parser, Debug)]
#[command(
    name = "jqui",
    about = "Interactive jq query builder with a beautiful TUI",
    version,
    author
)]
struct Args {
    /// Input JSON file (if not provided, reads from stdin)
    #[arg(value_name = "FILE")]
    input: Option<PathBuf>,

    /// Initial jq query to start with
    #[arg(short, long, value_name = "QUERY")]
    query: Option<String>,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,

    /// Validate jq installation and exit
    #[arg(long)]
    check: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    if args.debug {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_target(false)
            .init();
    }

    // Check jq installation if requested
    if args.check {
        return check_jq_installation();
    }

    // Read input JSON
    let json_input = read_input(args.input.as_ref()).await?;

    // Validate JSON
    json::parser::JsonParser::validate(&json_input)?;

    // Initialize and run the app
    let mut app = App::new(json_input, args.query)?;
    app.run().await?;

    Ok(())
}

/// Read input from file or stdin
async fn read_input(path: Option<&PathBuf>) -> Result<String> {
    match path {
        Some(file_path) => {
            tracing::debug!("Reading from file: {:?}", file_path);
            tokio::fs::read_to_string(file_path)
                .await
                .map_err(|e| anyhow::anyhow!("Failed to read file: {}", e))
        }
        None => {
            if atty::is(atty::Stream::Stdin) {
                // No stdin, enter interactive mode
                tracing::debug!("No input provided, entering interactive mode");
                Ok(String::from("{}"))
            } else {
                // Read from stdin
                tracing::debug!("Reading from stdin");
                use tokio::io::AsyncReadExt;
                let mut buffer = String::new();
                tokio::io::stdin()
                    .read_to_string(&mut buffer)
                    .await
                    .map_err(|e| anyhow::anyhow!("Failed to read from stdin: {}", e))?;
                Ok(buffer)
            }
        }
    }
}

/// Check if jq is installed and working
fn check_jq_installation() -> Result<()> {
    match jq::executor::check_jq() {
        Ok(version) => {
            println!("✓ jq is installed: {}", version);
            println!("✓ jqui is ready to use!");
            Ok(())
        }
        Err(e) => {
            eprintln!("✗ jq is not installed or not in PATH");
            eprintln!("  Error: {}", e);
            eprintln!();
            eprintln!("Please install jq:");
            eprintln!("  macOS:   brew install jq");
            eprintln!("  Ubuntu:  sudo apt-get install jq");
            eprintln!("  Windows: choco install jq");
            eprintln!();
            eprintln!("Or visit: https://stedolan.github.io/jq/download/");
            std::process::exit(1);
        }
    }
}

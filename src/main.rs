use std::fs;
use std::io;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

#[derive(Parser)]
#[command(version)]
struct Cli {
    src: Option<PathBuf>,
}

fn read_stdin() -> Result<String> {
    io::read_to_string(io::stdin()).context("failed to read stdin")
}

fn read_file(path: PathBuf) -> Result<String> {
    fs::read_to_string(path).context("failed to read file")
}

fn main() -> Result<()> {
    let args = Cli::parse();

    match args.src {
        Some(path) => {
            let input = read_file(path)?;
            println!("{}", input);
        }
        None => {
            let input = read_stdin()?;
            println!("{}", input);
        }
    }

    Ok(())
}

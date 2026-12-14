use std::fs;
use std::io;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

#[derive(Parser)]
#[command(version)]
struct Cli {
    src: Option<PathBuf>,
    #[arg(short, long)]
    out: Option<PathBuf>,
}

fn read_stdin() -> Result<String> {
    io::read_to_string(io::stdin()).context("failed to read stdin")
}

fn read_file(path: PathBuf) -> Result<String> {
    fs::read_to_string(path).context("failed to read file")
}

fn main() -> Result<()> {
    let args = Cli::parse();

    let source = match args.src {
        Some(path) => read_file(path)?,
        None => read_stdin()?,
    };

    let output = perejil::transpile(&source)?;

    match args.out {
        Some(path) => {
            fs::write(path, output).context("failed to write file")?;
        }
        None => {
            println!("{}", output);
        }
    }

    Ok(())
}

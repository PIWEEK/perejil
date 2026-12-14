use anyhow::{Context, Result};
use std::io::{self};

fn read_stdin() -> Result<String> {
    io::read_to_string(io::stdin()).context("failed to read stdin")
}

fn main() -> Result<()> {
    let input = read_stdin()?;
    println!("{}", input);
    Ok(())
}

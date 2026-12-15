use std::{error::Error, fs, path::PathBuf};

use base64::{Engine, prelude::BASE64_STANDARD};
use clap::Parser;

/// Simple program to decode base64 input file to output file
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Input file
    input: PathBuf,

    /// Output file
    output: PathBuf
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Args::parse();

    let input = cli.input.as_path();
    let output = cli.output.as_path();

    if input.try_exists()? == false {
        panic!("Input file does not exist!");
    } else if input.is_file() == false {
        panic!("Input is not a file!");
    }

    let decoded = BASE64_STANDARD.decode(fs::read(input)?.trim_ascii_end())?;
    
    fs::write(output, decoded)?;

    Ok(())
}

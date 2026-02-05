use clap::Parser;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;
use thiserror::Error;

use gcd_cargo_mvp_template::{format_summary, parse_channel, FeedError};

/// Render a concise summary of an RSS feed.
#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// File containing the RSS XML. Use '-' or omit to read from standard input.
    #[arg(value_name = "INPUT", default_value = "-")]
    input: String,

    /// Limit the number of items displayed.
    #[arg(short, long, value_name = "COUNT")]
    limit: Option<usize>,
}

#[derive(Debug, Error)]
enum AppError {
    #[error("failed to read feed input: {0}")]
    Read(#[from] io::Error),
    #[error(transparent)]
    Parse(#[from] FeedError),
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(args) {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Args) -> Result<String, AppError> {
    let data = read_input(&args.input)?;
    let channel = parse_channel(&data)?;
    Ok(format_summary(&channel, args.limit))
}

fn read_input(input: &str) -> Result<String, io::Error> {
    if input == "-" {
        let mut data = String::new();
        io::stdin().read_to_string(&mut data)?;
        return Ok(data);
    }

    fs::read_to_string(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_produces_summary_from_file() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let file_path = temp_dir.path().join("feed.xml");
        let feed = "<rss version=\"2.0\"><channel><title>Test</title><description>Desc</description></channel></rss>";
        fs::write(&file_path, feed).expect("write feed");

        let args = Args {
            input: file_path.to_string_lossy().into_owned(),
            limit: None,
        };

        let summary = run(args).expect("summary");
        assert!(summary.contains("Test"));
    }
}

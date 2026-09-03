use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use twidth::wrap::wrap_text;
use twidth::{resolve_width, validate_width, WidthError, DEFAULT_FALLBACK, MAX_WIDTH};

struct Config {
    fallback: u16,
    width: Option<u16>,
}

fn usage() -> String {
    format!(
        "twidth {version}\n\nusage: twidth [--fallback N] [--width N]\n\n  --fallback N  width used when COLUMNS is unset or junk (default {DEFAULT_FALLBACK})\n  --width N     force a width and skip detection\n  --help        print this text\n\nwidths must be between 1 and {MAX_WIDTH}\n",
        version = env!("CARGO_PKG_VERSION")
    )
}

fn parse_number(raw: &str) -> Result<u16, WidthError> {
    raw.trim()
        .parse::<u16>()
        .map_err(|_| WidthError::NotANumber(raw.trim().to_string()))
}

fn parse_args(args: &[String]) -> Result<Config, WidthError> {
    let mut config = Config {
        fallback: DEFAULT_FALLBACK,
        width: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--help" | "-h" => return Err(WidthError::HelpRequested),
            "--fallback" => {
                let raw = args
                    .get(index + 1)
                    .ok_or_else(|| WidthError::MissingValue("--fallback".to_string()))?;
                config.fallback = validate_width(parse_number(raw)?)?;
                index += 2;
            }
            "--width" => {
                let raw = args
                    .get(index + 1)
                    .ok_or_else(|| WidthError::MissingValue("--width".to_string()))?;
                config.width = Some(validate_width(parse_number(raw)?)?);
                index += 2;
            }
            other => return Err(WidthError::UnknownFlag(other.to_string())),
        }
    }
    Ok(config)
}

fn run(args: &[String]) -> Result<(), WidthError> {
    let config = parse_args(args)?;
    let width = config.width.unwrap_or_else(|| resolve_width(config.fallback)) as usize;
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.map_err(|err| WidthError::Io(err.to_string()))?;
        for piece in wrap_text(&line, width) {
            writeln!(out, "{piece}").map_err(|err| WidthError::Io(err.to_string()))?;
        }
    }
    out.flush().map_err(|err| WidthError::Io(err.to_string()))?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(WidthError::HelpRequested) => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("twidth: {err}");
            ExitCode::from(2)
        }
    }
}

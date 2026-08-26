//! Terminal width detection with a caller supplied fallback.

use std::env;
use std::fmt;

pub mod wrap;

pub const MIN_WIDTH: u16 = 20;
pub const MAX_WIDTH: u16 = 500;
pub const DEFAULT_FALLBACK: u16 = 80;

/// Everything that can go wrong while reading or applying a width.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WidthError {
    MissingColumn,
    NotANumber(String),
    ZeroWidth,
    TooWide(u16),
    UnknownFlag(String),
    MissingValue(String),
    HelpRequested,
    Io(String),
}

impl fmt::Display for WidthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WidthError::MissingColumn => write!(f, "COLUMNS is unset or empty"),
            WidthError::NotANumber(raw) => write!(f, "not a width: {raw}"),
            WidthError::ZeroWidth => write!(f, "width must be greater than zero"),
            WidthError::TooWide(value) => write!(f, "width {value} exceeds {MAX_WIDTH}"),
            WidthError::UnknownFlag(flag) => write!(f, "unknown flag {flag}"),
            WidthError::MissingValue(flag) => write!(f, "{flag} needs a value"),
            WidthError::HelpRequested => write!(f, "usage requested"),
            WidthError::Io(message) => write!(f, "io failure: {message}"),
        }
    }
}

impl std::error::Error for WidthError {}

/// Parse a raw width string, trimming surrounding whitespace first.
pub fn parse_width(raw: &str) -> Result<u16, WidthError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(WidthError::MissingColumn);
    }
    let value: u16 = trimmed
        .parse()
        .map_err(|_| WidthError::NotANumber(trimmed.to_string()))?;
    validate_width(value)
}

/// Reject zero and absurdly large widths before they reach the wrapper.
pub fn validate_width(value: u16) -> Result<u16, WidthError> {
    if value == 0 {
        return Err(WidthError::ZeroWidth);
    }
    if value > MAX_WIDTH {
        return Err(WidthError::TooWide(value));
    }
    Ok(value)
}

/// Ask the environment for a width. Fails when COLUMNS is absent or junk.
pub fn detect_width() -> Result<u16, WidthError> {
    match env::var("COLUMNS") {
        Ok(raw) => parse_width(&raw),
        Err(_) => Err(WidthError::MissingColumn),
    }
}

/// Detected width when it is sane, otherwise the fallback.
pub fn resolve_width(fallback: u16) -> u16 {
    match detect_width() {
        Ok(width) if width >= MIN_WIDTH => width,
        _ => fallback,
    }
}

use twidth::wrap::{display_width, wrap_line, wrap_text};
use twidth::{parse_width, WidthError};

#[test]
fn counts_plain_text() {
    assert_eq!(display_width("nginx"), 5);
}

#[test]
fn ignores_ansi_sequences() {
    assert_eq!(display_width("\u{1b}[31merror\u{1b}[0m"), 5);
}

#[test]
fn wraps_on_word_boundaries() {
    let lines = wrap_line("upstream timed out while reading", 14);
    assert_eq!(lines, vec!["upstream timed", "out while", "reading"]);
}

#[test]
fn hard_breaks_long_tokens() {
    let lines = wrap_line("aaaaaaaaaaaa", 5);
    assert_eq!(lines, vec!["aaaaa", "aaaaa", "aa"]);
}

#[test]
fn keeps_blank_lines() {
    let lines = wrap_text("one\n\ntwo", 40);
    assert_eq!(lines, vec!["one", "", "two"]);
}

#[test]
fn rejects_zero_and_huge() {
    assert_eq!(parse_width("0"), Err(WidthError::ZeroWidth));
    assert_eq!(parse_width("900"), Err(WidthError::TooWide(900)));
    assert_eq!(parse_width(" 72 "), Ok(72));
}

#[test]
fn rejects_junk() {
    assert_eq!(
        parse_width("wide"),
        Err(WidthError::NotANumber("wide".to_string()))
    );
    assert_eq!(parse_width("   "), Err(WidthError::MissingColumn));
}

//! Width aware wrapping that never splits an ANSI escape sequence.

/// Printable width of a string, ignoring CSI escape sequences.
pub fn display_width(input: &str) -> usize {
    let mut width = 0usize;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for tail in chars.by_ref() {
                    if tail.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        width += 1;
    }
    width
}

/// Split one token into pieces that each fit inside `width` columns.
fn split_token(token: &str, width: usize) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut buffer = String::new();
    for ch in token.chars() {
        buffer.push(ch);
        if display_width(&buffer) >= width {
            pieces.push(std::mem::take(&mut buffer));
        }
    }
    if !buffer.is_empty() {
        pieces.push(buffer);
    }
    pieces
}

/// Wrap a single line on word boundaries, hard breaking oversized tokens.
pub fn wrap_line(line: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![line.to_string()];
    }
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in line.split_whitespace() {
        let pieces = if display_width(word) > width {
            split_token(word, width)
        } else {
            vec![word.to_string()]
        };
        for piece in pieces {
            if current.is_empty() {
                current.push_str(&piece);
            } else if display_width(&current) + 1 + display_width(&piece) <= width {
                current.push(' ');
                current.push_str(&piece);
            } else {
                out.push(std::mem::take(&mut current));
                current.push_str(&piece);
            }
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// Wrap a whole block, keeping blank lines blank so records stay readable.
pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.split('\n') {
        if line.trim().is_empty() {
            out.push(String::new());
        } else {
            out.extend(wrap_line(line, width));
        }
    }
    out
}

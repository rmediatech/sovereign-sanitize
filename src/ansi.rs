//! # ANSI & Control-Character Log Scrubber (OJP)

/// Strip ANSI escape sequences (CSI `\x1b[...`, OSC `\x1b]...\x07|\x1b\\`, C1 `\u{009b}...`,
/// ESC-pair) and unsafe control characters, preserving `\n` and `\t` for structured logs.
pub fn scrub_ansi(input: &str) -> String {
    scrub_ansi_bounded(input, true, usize::MAX)
}

/// Bounded ANSI & control-character scrubber with explicit newline policy and byte ceiling.
pub fn scrub_ansi_bounded(input: &str, allow_newlines: bool, max_bytes: usize) -> String {
    let mut out = String::with_capacity(input.len().min(max_bytes));
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    chars.next();
                    for n in chars.by_ref() {
                        if ('@'..='~').contains(&n) { break; }
                    }
                }
                Some(']') => {
                    chars.next();
                    while let Some(n) = chars.next() {
                        if n == '\x07' { break; }
                        if n == '\x1b' && chars.peek() == Some(&'\\') { chars.next(); break; }
                    }
                }
                Some(_) => { chars.next(); }
                None => {}
            }
        } else if c == '\u{009b}' {
            for n in chars.by_ref() {
                if ('@'..='~').contains(&n) { break; }
            }
        } else if c == '\n' {
            let push_ch = if allow_newlines { '\n' } else { ' ' };
            if out.len() + push_ch.len_utf8() > max_bytes { break; }
            out.push(push_ch);
        } else if c == '\r' || c == '\t' {
            let push_ch = if allow_newlines && c == '\t' { '\t' } else { ' ' };
            if out.len() + push_ch.len_utf8() > max_bytes { break; }
            out.push(push_ch);
        } else if !c.is_control() {
            if out.len() + c.len_utf8() > max_bytes { break; }
            out.push(c);
        }
    }
    out
}

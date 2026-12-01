//! # CSV / Spreadsheet Formula Injection Defense (OJP)

use crate::ansi::scrub_ansi;

/// Neutralize spreadsheet formula triggers (`=`, `+`, `-`, `@`, leading tab/CR)
/// after scrubbing ANSI/control characters.
pub fn neutralize_formula(input: &str) -> String {
    let raw_trimmed = input.trim_start_matches(' ');
    let raw_tab_or_cr = raw_trimmed.starts_with('\t') || raw_trimmed.starts_with('\r');
    let cleaned = scrub_ansi(input).replace(['\r', '\n', '\t'], " ");
    let trimmed = cleaned.trim_start();
    if raw_tab_or_cr || trimmed.starts_with(['=', '+', '-', '@']) {
        format!("'{cleaned}")
    } else {
        cleaned
    }
}

/// Sanitize and UTF-8-safely bound a CSV or ledger display field.
pub fn sanitize_csv_field(input: &str, max_bytes: usize) -> String {
    let safe = neutralize_formula(input);
    if safe.len() <= max_bytes {
        return safe;
    }
    let mut end = max_bytes;
    while end > 0 && !safe.is_char_boundary(end) {
        end -= 1;
    }
    safe[..end].to_string()
}

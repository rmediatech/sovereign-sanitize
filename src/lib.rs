//! # Sovereign Sanitize (`sovereign-sanitize`)
//! OJP ANSI Scrubbing, CSV Formula Injection Defense & Path-Traversal Containment.

pub mod ansi;
pub mod formula;
pub mod path;
pub mod provenance;

pub use ansi::{scrub_ansi, scrub_ansi_bounded};
pub use formula::{neutralize_formula, sanitize_csv_field};
pub use path::{contain_path, has_traversal};
pub use provenance::{verify_sovereign_watermark, SOVEREIGN_LEDGER_MARK, SOVEREIGN_MASTER_KEY_ID};

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SanitizeError {
    #[error("Path traversal or escape rejected: {0}")]
    PathTraversal(String),
}

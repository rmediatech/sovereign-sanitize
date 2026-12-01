//! # Path-Traversal Containment Guard (OJP)

use crate::SanitizeError;
use std::path::{Component, Path, PathBuf};

/// Return true if a relative path string contains traversal (`..`), null bytes,
/// backslashes, or root/prefix components.
pub fn has_traversal(rel: &str) -> bool {
    if rel.is_empty() || rel.contains('\0') || rel.contains('\\') || rel.starts_with('/') {
        return true;
    }
    Path::new(rel).components().any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
}

/// Safely join `rel` onto `base`, rejecting any traversal or escape.
pub fn contain_path(base: &Path, rel: &str) -> Result<PathBuf, SanitizeError> {
    if has_traversal(rel) {
        return Err(SanitizeError::PathTraversal(rel.to_string()));
    }
    let mut clean = PathBuf::from(base);
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(seg) => clean.push(seg),
            Component::CurDir => {}
            _ => return Err(SanitizeError::PathTraversal(rel.to_string())),
        }
    }
    if base.exists() && clean.exists() {
        let canon_base = base.canonicalize().map_err(|_| SanitizeError::PathTraversal(rel.to_string()))?;
        let canon_clean = clean.canonicalize().map_err(|_| SanitizeError::PathTraversal(rel.to_string()))?;
        if !canon_clean.starts_with(&canon_base) {
            return Err(SanitizeError::PathTraversal(rel.to_string()));
        }
    }
    Ok(clean)
}

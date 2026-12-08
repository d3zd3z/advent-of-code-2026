//! Shared helpers for the Advent of Code 2026 solutions.

use std::fs;
use std::path::Path;

/// Read the puzzle input. Uses the first command-line argument as the path,
/// falling back to `default` if no argument is given.
pub fn read_input(default: impl AsRef<Path>) -> String {
    let path = std::env::args()
        .nth(1)
        .map(Into::into)
        .unwrap_or_else(|| default.as_ref().to_path_buf());
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}

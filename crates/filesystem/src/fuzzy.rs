//! Prefix-prioritized CWD fuzzy file search (`FS-10`, `Ctrl+Shift+F`).

use crate::{FsEntry, FsEntryKind};

/// Searches `entries` in the current directory for `query`, skipping virtual `ShowDisks`/`GoUp`
/// tiles, prioritizing prefix matches first, then substring matches, then fuzzy subsequence matches.
#[must_use]
pub fn fuzzy_search_entries(entries: &[FsEntry], query: &str, max_results: usize) -> Vec<FsEntry> {
    let q = query.trim().to_ascii_lowercase();
    let mut scored: Vec<(u8, usize, &FsEntry)> = Vec::new();

    for (idx, entry) in entries.iter().enumerate() {
        if matches!(entry.kind, FsEntryKind::ShowDisks | FsEntryKind::GoUp) {
            continue;
        }
        if q.is_empty() {
            scored.push((0, idx, entry));
            continue;
        }

        let name_lower = entry.name.to_ascii_lowercase();
        if name_lower.starts_with(&q) {
            scored.push((0, name_lower.len(), entry));
        } else if name_lower.contains(&q) {
            scored.push((1, name_lower.len(), entry));
        } else if is_subsequence(&q, &name_lower) {
            scored.push((2, name_lower.len(), entry));
        }
    }

    scored.sort_by(|a, b| {
        a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)).then_with(|| {
            a.2.name
                .to_ascii_lowercase()
                .cmp(&b.2.name.to_ascii_lowercase())
        })
    });

    scored
        .into_iter()
        .take(max_results)
        .map(|(_, _, entry)| entry.clone())
        .collect()
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut h_chars = haystack.chars();
    for nc in needle.chars() {
        if !h_chars.any(|hc| hc == nc) {
            return false;
        }
    }
    true
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn entry(name: &str, kind: FsEntryKind) -> FsEntry {
        FsEntry {
            name: name.to_owned(),
            path: PathBuf::from(format!("/tmp/{name}")),
            kind,
            hidden: false,
            size_bytes: None,
            modified_unix_secs: None,
            icon_key: "file".to_owned(),
            type_label: "file".to_owned(),
            special: None,
        }
    }

    #[test]
    fn prioritizes_prefix_then_substring_then_subsequence_and_skips_virtual_items() {
        let list = vec![
            entry("Show disks", FsEntryKind::ShowDisks),
            entry("Go up", FsEntryKind::GoUp),
            entry("my_cargo_helper.rs", FsEntryKind::File),
            entry("Cargo.toml", FsEntryKind::File),
            entry("c_a_r_g_o.txt", FsEntryKind::File),
            entry("readme.md", FsEntryKind::File),
        ];

        let hits = fuzzy_search_entries(&list, "cargo", 5);
        let names: Vec<&str> = hits.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["Cargo.toml", "my_cargo_helper.rs", "c_a_r_g_o.txt"]
        );
    }
}

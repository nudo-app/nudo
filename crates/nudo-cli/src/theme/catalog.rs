//! The catalog of embedded themes (ADR 0132): 20 themes, one per variant of nine well-known
//! families, each taken from the sheet its own repository publishes and keeping that repository's
//! licence. `catalog/manifest.toml` says where each comes from, `catalog/src/` holds the sheets
//! in Ghostty format, and `catalog/<name>.toml` are generated from both by a test; `table.rs`,
//! generated with them, lists the files.

mod table;

pub(crate) use table::CATALOG;

#[cfg(test)]
mod tests;

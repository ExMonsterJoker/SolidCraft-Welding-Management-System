//! Offline WASM Component Model adapter for the SolidCraft Welding Management plugin.
//!
//! Targets `wasm32-unknown-unknown` wrapped with `wasm-tools component new` (no WASI adapter)
//! against SolidCraft's `panel-dialog-plugin` WIT world. See
//! `docs/rfcs/rfc-001-solidcraft-welding-management-plugin.md`.

pub mod cad_bridge;
pub mod storage_io;
pub mod ui_tree;

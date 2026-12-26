//! Pure-Rust welding engineering core for the SolidCraft Welding Management plugin.
//!
//! Implements the data schema, ASME Section IX (2025) / VIII Div. 1 / B31.3 compliance
//! validator, groove-aware BOQ calculator, deterministic CSV/JSON exporters, and schema
//! migration helpers defined in `docs/rfcs/rfc-001-solidcraft-welding-management-plugin.md`.

pub mod boq;
pub mod export;
pub mod migrate;
pub mod schema;
pub mod validator;

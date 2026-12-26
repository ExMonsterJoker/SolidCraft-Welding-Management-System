# SolidCraft — Welding Management System

An offline, CAD-native **Welding Management** plugin for [SolidCraft](https://github.com/tangency-labs/solidcraft), built as a Rust WebAssembly Component Model plugin with zero external runtime dependencies.

- **RFC:** [docs/rfcs/rfc-001-solidcraft-welding-management-plugin.md](docs/rfcs/rfc-001-solidcraft-welding-management-plugin.md)
- **Roadmap & Milestones:** [ROADMAP.md](ROADMAP.md)
- **Plugin Manifest:** [plugin.json](plugin.json)

## Key Design Goals

- **100% offline & sandboxed:** Targets `wasm32-unknown-unknown` wrapped with `wasm-tools component new` (no WASI, sockets, HTTP, or fetch imports).
- **Pure-Rust core (`weld-core`):** All ASME Section IX (2025), ASME VIII Div. 1, and ASME B31.3 validation rules, groove geometry, and BOQ calculations are isolated in a host-independent crate tested natively with `cargo test`.
- **Portable `.sc` storage:** Persists project config in `data.json` and large tables in partitioned `blobs/*.json` via SolidCraft's `storage@0.1` capability.
- **Native drawing output:** Places weld symbols and notes via SolidCraft's `commands@0.2` API (`drawing.manual_weld.*`, `drawing.note.*`, `inspect.measure`) so `.sc` files open intact without the plugin installed.

## Repository Layout

```text
.
├── Cargo.toml                  # Workspace manifest (weld-core, weld-plugin-wasm)
├── plugin.json                 # SolidCraft plugin manifest
├── icons/welding.svg           # Theme-compatible SVG icon
├── docs/rfcs/                  # Architecture & specification RFCs
├── ROADMAP.md                  # Milestone roadmap (M0–M5)
└── crates/
    ├── weld-core/              # Pure-Rust schema, validator, BOQ, export, migrate
    │   └── tests/
    │       ├── golden_asme_ix.rs
    │       └── fixtures/       # GT-01..GT-06 hand-calculated golden fixtures
    └── weld-plugin-wasm/       # Thin SolidCraft WASM Component adapter
```

## License

Dual-licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

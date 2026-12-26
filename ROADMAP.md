# Roadmap & Milestones

Derived from [RFC-001 v0.5](docs/rfcs/rfc-001-solidcraft-welding-management-plugin.md) and aligned with `@AlexanderMech`'s reply on [solidcraft#24180 (comment #8089395733)](https://github.com/tangency-labs/solidcraft/issues/24180#issuecomment-8089395733) (2026-12-26).

**Locked M1 Pilot Template:** Piping Isometric (`ASME B31.3`) — matches the existing `GT-01`–`GT-06` golden verification fixtures.
**Agreed Core/Plugin Split:** Plugin owns WPS/PQR qualification & code checks; SolidCraft core owns weld numbers, symbols, weld map, and weld table. Build `weld-core` first (no ETA yet on `weld.export` additions).

---

## M0 — Repository Foundation & SolidCraft Plugin Compliance
**Status:** Done

- [x] Author and align [RFC-001](docs/rfcs/rfc-001-solidcraft-welding-management-plugin.md) with SolidCraft's `craft:plugin@0.2.0` contract (`panel-dialog-plugin`, `commands@0.2`, `storage@0.1`, `ui@0.1`, `forms@0.1`, `dialog@0.1`, `design@0.1`).
- [x] Verify exact command IDs against SolidCraft (`storage.{get,set,patch,delete_blob,list}`, `drawing.manual_weld.{add,edit,inspect,remove}`, `drawing.note.{add,edit,delete,inspect}`, `inspect.measure`).
- [x] Confirm `drawing.table.add` only supports `parts_list` and `revision` kinds (locking in the v1.0 Weld Map fallback).
- [x] Create public GitHub repository, Cargo workspace (`weld-core`, `weld-plugin-wasm`), `plugin.json`, `icons/welding.svg`, and dual `MIT OR Apache-2.0` licenses.
- [x] Place `golden_asme_ix.rs` and `GT-01`–`GT-06` fixtures in `crates/weld-core/tests/`.

---

## M1 — `weld-core` Pure-Rust Engine (Pilot: Piping Isometric / ASME B31.3)
**Status:** Next

Implement the host-independent engineering engine in `crates/weld-core`:

- [ ] `schema.rs`: `WeldingDocument` v0.3.0 structs and enums (`PwhtCondition`, `GmawTransferMode`, `FluidService`, `VesselJointCategory`, `WeldingProcess` with ISO 4063 codes). Tolerant deserialization (no `deny_unknown_fields` on persisted `.sc` storage) and `Option<T>` for nullable fields imported from `weld.export`.
- [ ] `validator.rs`: Deterministic ASME IX (2025) & B31.3 rules (`E-REF-01`, `E-PQR-01`, `E-MPROC-01`, `E-PNO-01`, `E-THK-01` 6-tier `Table QW-451.1` + exemptions, `E-PASS-01`, `E-FILL-01`, `E-GMAW-01`, `E-PREHEAT-01`, `E-PWHT-01`, `E-CVN-01`, `E-B313-NDT-01`, `W-B313-EXT-01`, `E-VIII-CAT-01`, `W-LIB-01`).
- [ ] `boq.rs`: Groove-aware cross-section area, multi-process consumable mass (kg), Dia-Inch, NDT length rollups, and repair/void exclusion subtotals.
- [ ] `export.rs`: Deterministic CSV & JSON weld register and BOQ serializers.
- [ ] `migrate.rs`: Schema version checks and SHA-256 shop WPS library snapshot diffing.

**Exit Gate:**
- All 6 golden fixtures (`GT-01`–`GT-06`) pass unmodified under `cargo test -p weld-core --test golden_asme_ix`.
- Validation runs in < 5 ms for 1,000 welds.
- Zero `unwrap`/`expect`/`panic`/`unsafe` in non-test code.

---

## M2 — WASM Component, `.sc` Storage & Headless CLI Verification
**Status:** Planned

Wire `crates/weld-plugin-wasm` to SolidCraft's plugin runtime:

- [ ] Add `wit-bindgen` against SolidCraft's `crates/craft-plugin/wit/plugin.wit` (`panel-dialog-plugin` world).
- [ ] Build `solidcraft-welding.wasm` via `wasm32-unknown-unknown` + `wasm-tools component new` (no WASI adapter).
- [ ] Implement `storage_io.rs` using `data.json` (`storage.get`/`set`/`patch`) + partitioned `blobs/{components,procedures,welds}.json` (WIT `storage.get-blob`/`put-blob`, `data_format: 1`).
- [ ] Implement granted-folder file I/O for `import-wps-library` (`wps-library`, read-only) and `export-boq-csv` (`boq-exports`, write-only).
- [ ] Add synthetic JSON test cases and verify with `solidcraft-cli plugin check` and `solidcraft-cli plugin test --json --require-cases`.

---

## M3 — Docked Panel UI, Quick-Tag Dialog Hook & Native Drawing Sync
**Status:** Planned

- [ ] Implement `ui_tree.rs`: `ui-provider.describe` matching `runtime.ui` and flat slash-path `ui.set-data` updates within the 1 MiB per-panel cap (`/header`, `/tabs/welds`, `/tabs/components`, `/tabs/procedures`, `/tabs/boq`, `/diagnostics`).
- [ ] Implement `dialog-provider.update-fields` for `quick-tag-weld` (≤ 5 primary fields, sticky defaults).
- [ ] Implement ≤ 3-click `bulk-assign-wps` with qualified WPS candidates ranked first.
- [ ] Implement `cad_bridge.rs`: `sync-weld-map` emitting native `drawing.manual_weld.*` symbols and `drawing.note.*` callouts, plus the v1.0 Weld Map fallback (docked panel + CSV/SVG export).
- [ ] Re-check overlap with SolidCraft **W55** (weld map & sequence, `@0rdnungsamt`) and **W71** (NDT planner & inspection record) before building duplicate UI/map features.
- [ ] Implement `on-design-changed` listener for `design.changed` and `design.links_changed`.

---

## M4 — Pressure Vessel (ASME VIII Div. 1) & Structural Templates
**Status:** Planned

- [ ] Full `PressureVessel` workflow: `UW-3` Categories A–F, `UW-12` Joint Types 1–8, and `joint_efficiency_e`.
- [ ] `StructuralSteel` template support.
- [ ] Add golden fixtures (`GT-07`+) covering ASME VIII Div. 1 and Structural rules.
- [ ] Optional upgrade to `panel-dialog-plugin-v2` (bindable button `enabled` state) and integration adapter for SolidCraft's native 3D `weld.export` (no ETA yet):
  - Map joined parts from a variable-length list (not fixed `Item A` / `Item B`, per `#35208` / multi-part welds) and read material/thickness from part records.
  - Consume `joint_length_mm` + continuous deposited length (`W100`; intermittent welds already export `deposited_length_mm`).
  - Treat the boolean field-weld flag (`W102`) as **Field vs. Unspecified** (unset does not mean explicit Shop weld).
  - Map `PAUT`/`PMI` via the exported NDT note while core supports `VT`/`PT`/`MT`/`UT`/`RT`.
  - Treat all nullable `weld.export` fields as optional (`Option<T>`), and re-check overlap with **W38** (filler rod & process/WPS library).

---

## M5 — Packaging, GitHub Releases & SolidCraft URL Distribution
**Status:** Planned

- [ ] Package release `.zip` containing only `plugin.json`, `solidcraft-welding.wasm`, and `icons/welding.svg` (no source or tests).
- [ ] Publish versioned GitHub Release (`v0.1.0`) with SHA-256 digest.
- [ ] Verify end-to-end **Install from URL…** and in-app update flow via `updates.github`.

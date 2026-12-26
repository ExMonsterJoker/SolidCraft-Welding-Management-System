# RFC-001: SolidCraft Offline WASM Welding Management Plugin

| Field | Specification |
| --- | --- |
| **RFC Status** | Draft (v0.5 — Aligned with SolidCraft `#24180` Feedback) |
| **Date** | 2026-12-26 |
| **Plugin ID** | `solidcraft-welding` |
| **Target Host** | SolidCraft Desktop (`crates/craft-plugin` + `crates/craft-plugin-wasm`) |
| **WIT World** | `panel-dialog-plugin` (or `panel-dialog-plugin-v2` for bindable button `enabled` state; includes `command-plugin`, `storage@0.1`, `forms@0.1`, `design@0.1`, `ui@0.1`, `dialog@0.1`) |
| **Data Schema** | `SolidCraftWeldingDocument` v0.3.0 (Canonical mm / °C JSON) |
| **Primary Stack** | Rust (`wasm32-unknown-unknown` + `wasm-tools component new` without WASI adapter), `serde`, `serde_json`, `wit-bindgen`, `csv` |

## 1. Context, Scope Boundary & Architectural Goals

PRD v0.2 defines an offline, CAD-native welding management system covering **template-driven Welding Maps**, **BOM-linked `Item A` / `Item B` metallurgy**, **many-to-many ASME Section IX WPS/PQR validation**, and **groove-aware BOQ/BOM exports**.

### Code-Validation Scope Statement (v0.1)

Per ASME Section IX (`QW-200.1(b)`), a legal production WPS must document *all* essential, nonessential, and applicable supplementary essential variables. To prevent false assurance:

* **Automated in v0.1:** Core metallurgical, thickness, multi-process, preheat, PWHT, impact-test, and construction-code gates (`QW-200.4(b)`, `QW-202.2/.3/.4`, `QW-403.6/.9/.11`, `QW-404.4/.5/.30/.32`, `QW-406.1/.3`, `QW-407.1/.2`, `QW-409.1/.2`, `Table QW-451.1`, `ASME VIII Div. 1 UW-3/UW-12`, and `ASME B31.3 para. 341.3.1(a)`).

* **Explicitly Deferred:** Nonessential technique, electrical, and gas flow details are displayed in the UI as `"Engineer-Verified Outside Plugin"` rather than claiming full automated ASME IX certification.

### Upstream Boundary (SolidCraft `#24180`)

Confirmed with `@AlexanderMech` on [solidcraft#24180 (comment #8089395733)](https://github.com/tangency-labs/solidcraft/issues/24180#issuecomment-8089395733) (2026-12-26):

* **Plugin owns:** WPS/PQR qualification and code-compliance checks (ASME IX, B31.3, VIII Div. 1, Structural). Code qualification is out of scope for SolidCraft core.
* **SolidCraft core owns:** Weld numbering, 3D/drawing symbols, weld map, and weld table.
* **Overlap watch list:** Re-evaluate plugin scope before implementing overlapping features once these core items land:
  * **W38** (*In work*) — Filler rod and process library (including WPS and parameters).
  * **W71** (*In work*) — NDT planner and inspection record.
  * **W55** (*Claimed by `@0rdnungsamt`*) — Weld map and sequence (sequence on main via `#29436`; weld map still to come).

### Core Architectural Goals

* **Zero external runtime dependencies:** Operate 100% offline inside Wasmtime with no WASI, sockets, HTTP, or fetch imports.

* **Stateless guest, durable `.sc` storage:** Persist all authoritative engineering state inside the design's `storage@0.1` namespace across stateless invocations.

* **Native drawing portability:** Emit visible weld callouts and weld map tables via SolidCraft's native `commands@0.2` surface so `.sc` files open intact without the plugin installed.

* **Pure-Rust testability:** Isolate all ASME Section IX validation, groove geometry, and BOQ math in a host-independent Rust crate (`weld-core`) so 100% of engineering logic runs under native `cargo test`.

## 2. System Architecture & Crate Boundaries

SolidCraft's plugin runtime splits into `crates/craft-plugin` (WIT contract, manifest schema, permissions, typed host errors) and `crates/craft-plugin-wasm` (Wasmtime execution under strict fuel, memory, host-call, and wall-time ceilings).

### Workspace Layout

```
solidcraft-welding/
├── plugin.json                    # Manifest, capabilities, ribbon_groups, resource limits
├── icons/
│   └── welding.svg                # Package-relative theme-compatible SVG icon
├── crates/
│   ├── weld-core/                 # Pure Rust library (no WASM imports, 100% native cargo test)
│   │   ├── schema.rs              # serde structs matching v0.3.0 JSON schema
│   │   ├── validator.rs           # Deterministic ASME IX 2025, VIII Div. 1 & B31.3 engine
│   │   ├── boq.rs                 # Groove cross-section, multi-process consumable & NDT math
│   │   ├── export.rs              # Deterministic CSV & JSON register serializers
│   │   └── migrate.rs             # Schema version checks & shop WPS library diffing
│   └── weld-plugin-wasm/          # Thin cdylib targeting wasm32-unknown-unknown + wasm-tools component new (no WASI adapter)
│       ├── lib.rs                 # wit-bindgen exports (command entries, listeners, ui-provider)
│       ├── storage_io.rs          # storage@0.1 (storage.get/set/patch + WIT storage.put-blob/get-blob) chunked JSON I/O
│       ├── ui_tree.rs             # Declarative native egui panel spec + ui.set-data payloads
│       └── cad_bridge.rs          # commands@0.2 calls for bubbles, tables & CAD fallbacks
└── tests/
    └── golden_asme_ix.rs          # Hand-calculated ASME IX 2025 + BOQ golden verification suite

```

## 3. Manifest (`plugin.json`), Capabilities & Security Model

SolidCraft enforces least-privilege execution through `plugin.json`, verified ahead of runtime via `solidcraft-cli plugin check` and `plugin.inspect`.

```json
{
  "id": "solidcraft-welding",
  "name": "Welding Management",
  "version": "0.1.0",
  "capabilities": [
    "commands@0.2",
    "storage@0.1",
    "ui@0.1",
    "forms@0.1",
    "dialog@0.1",
    "design@0.1"
  ],
  "runtime": {
    "module": "solidcraft-welding.wasm",
    "data_format": 1,
    "commands": [
      "storage.get",
      "storage.set",
      "storage.patch",
      "storage.delete_blob",
      "storage.list",
      "drawing.manual_weld.add",
      "drawing.manual_weld.edit",
      "drawing.manual_weld.inspect",
      "drawing.manual_weld.remove",
      "drawing.note.add",
      "drawing.note.edit",
      "drawing.note.delete",
      "drawing.note.inspect",
      "inspect.measure"
    ],
    "entries": [
      {
        "name": "open-panel",
        "effect": "read",
        "input_schema": {
          "type": "object",
          "properties": {},
          "x-solidcraft-dialog": false
        }
      },
      {
        "name": "quick-tag-weld",
        "effect": "edit",
        "dialog_hook": true,
        "input_schema": {
          "type": "object",
          "properties": {}
        }
      },
      {
        "name": "bulk-assign-wps",
        "effect": "edit",
        "input_schema": {
          "type": "object",
          "properties": {}
        }
      },
      {
        "name": "sync-weld-map",
        "effect": "edit",
        "input_schema": {
          "type": "object",
          "properties": {}
        }
      },
      {
        "name": "import-wps-library",
        "effect": "edit",
        "input_schema": {
          "type": "object",
          "properties": {}
        }
      },
      {
        "name": "export-boq-csv",
        "effect": "read",
        "input_schema": {
          "type": "object",
          "properties": {}
        }
      },
      {
        "name": "on-design-changed",
        "effect": "read",
        "host_ui": false,
        "input_schema": {
          "type": "object",
          "properties": {}
        }
      }
    ],
    "listeners": [
      {
        "entry": "on-design-changed",
        "on": ["design.changed", "design.links_changed"]
      }
    ],
    "ribbon_groups": [
      {
        "label": "Welding",
        "icon": "icons/welding.svg",
        "entries": ["open-panel", "quick-tag-weld", "sync-weld-map", "export-boq-csv"]
      }
    ],
    "permissions": {
      "files": [
        { "name": "wps-library", "read": true, "write": false },
        { "name": "boq-exports", "read": false, "write": true }
      ]
    },
    "limits": {
      "fuel": 500000000,
      "memory_mib": 64,
      "host_calls": 256,
      "deadline_ms": 2000
    },
    "ui": {
      "ui_version": 1,
      "panels": [
        {
          "id": "welding-manager",
          "title": "Welding Management",
          "zones": ["right", "bottom"],
          "layout": {
            "root": 0,
            "nodes": [
              {
                "widget": {
                  "table": {
                    "bind": "/tabs/welds",
                    "row_id": "id",
                    "columns": [
                      { "key": "id", "label": "Joint ID", "unit": null },
                      { "key": "wps", "label": "WPS", "unit": null },
                      { "key": "status", "label": "Status", "unit": null }
                    ],
                    "select": "multi",
                    "on_select": null,
                    "on_edit": null
                  }
                }
              }
            ]
          }
        }
      ],
      "workspaces": []
    }
  }
}
```

### Security & Sandbox Rules

* **No silent file access:** Local file access uses `files.read-file` / `files.write-file` built into `commands@0.2` and gated by `runtime.permissions.files`. `import-wps-library` and `export-boq-csv` operate strictly inside user-approved named local folders (`wps-library`, `boq-exports`) granted during installation; any attempt to read or write outside those folders triggers a host refusal and immediately poisons the scratch transaction.

* **Host-call budget ceiling:** SolidCraft's default `max_host_calls` ceiling is `256`. Large `sync-weld-map` runs needing more than 256 host calls can request `"host_calls": 512` once the user raises `max_host_calls` in **Preferences > Plugins** or via `--plugin-limits`.

* **Command allowlist audit requirement:** Exact command names for native drawing tables and geometric queries have been checked against the SolidCraft command registry; `drawing.table.add` currently supports only `parts_list` and `revision` kinds. Any missing CAD read command degrades cleanly to manual input.

## 4. Rust `serde` Data Layer (`crates/weld-core`)

### Dependency Discipline

Restrict `weld-core` dependencies to keep the WASM binary lean and fuel-efficient:

* `serde = { version = "1", features = ["derive"] }`

* `serde_json = "1"`

* `csv = "1"` (store ISO dates as validated `String` `YYYY-MM-DD`)

* `sha2 = "0.10"` (lightweight SHA-256 digest for detecting stale shop WPS library snapshots)

### Core `serde` Structs (v0.3.0 Schema — Code-Aligned)

Key upgrades from v0.2.1:

1. Replaced `pwht_required: bool` with `PwhtCondition` enum (`QW-407.1`) plus optional temperature/hold-time limits (`QW-407.2`).

2. Added `preheat_min_c` (`QW-406.1`), `interpass_max_c` (`QW-406.3`), `single_pass_over_13mm` (`QW-403.9`), `gmaw_transfer_mode` (`QW-409.2`, `QW-404.32`), `shielding_gas`/`backing_gas` (`QW-408.2/.9`), and PQR certification fields (`QW-201` / `Form QW-483`).

3. Added `FluidService` (`ASME B31.3 para. 300.2`) to `ProjectConfig`, and `vessel_joint_category` (`UW-3` Categories `A, B, C, D, F`), `uw12_joint_type` (`1`–`8`), and `joint_efficiency_e` to `WeldRecord`.

4. Added optional ISO 4063 (2023) numeric process code mapping (`141`, `111`, etc.).

```
use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: &str = "0.3.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeldingDocument {
    pub schema_version: String,
    pub project: ProjectConfig,
    pub components: Vec<BomComponent>,
    pub groups: Vec<WeldGroup>,
    pub groove_presets: Vec<GroovePreset>,
    pub pqrs: Vec<PqrRecord>,
    pub wpss: Vec<WpsRecord>,
    pub welds: Vec<WeldRecord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateType {
    PipingIsometric,
    PressureVessel,
    StructuralSteel,
}

/// ASME B31.3 para. 300.2 Fluid Service categories
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FluidService {
    Normal,
    CategoryD,
    CategoryM,
    SevereCyclic,
    ElevatedTemperature,
    HighPressure,
}

/// ASME VIII Div. 1 (2025) UW-3 Joint Categories (includes Category F)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum VesselJointCategory {
    A, B, C, D, F,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WeldingProcess {
    Gtaw, Smaw, Gmaw, Fcaw, Saw, Paw, Llbw,
}

impl WeldingProcess {
    /// Optional ISO 4063:2023 numeric process reference
    pub fn iso_4063_code(self) -> &'static str {
        match self {
            Self::Smaw => "111",
            Self::Saw  => "121",
            Self::Gmaw => "135",
            Self::Fcaw => "136",
            Self::Gtaw => "141",
            Self::Paw  => "15",
            Self::Llbw => "52",
        }
    }
}

/// ASME IX QW-409.2 / QW-404.32 GMAW transfer mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GmawTransferMode {
    Spray,
    Globular,
    Pulsed,
    ShortCircuiting,
}

/// ASME IX QW-407.1 PWHT essential variable conditions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PwhtCondition {
    NoPwht,
    BelowLowerTransformation,
    AboveUpperTransformation,
    AboveUpperThenBelowLower,
    BetweenTransformationTemps,
    SpecifiedTempRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum NdtMethod {
    Vt, Rt, Ut, Mt, Pt,
    /// Not yet a native SolidCraft NDT enum; map via core's NDT note field until added.
    Paut,
    /// Not yet a native SolidCraft NDT enum; map via core's NDT note field until added.
    Pmi,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PqrProcessRecord {
    pub process: WeldingProcess,
    pub gmaw_transfer_mode: Option<GmawTransferMode>,
    pub f_number: String,
    pub a_number: Option<String>,
    pub aws_classification: String,
    pub deposited_thickness_t_mm: f64,
    pub single_pass_over_13mm: bool,
    pub shielding_gas: Option<String>,
    pub backing_gas: Option<String>,
    pub max_heat_input_kj_mm: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PqrRecord {
    pub id: String,
    pub pqr_no: String,
    pub qualified_date: String,
    /// ASME IX QW-201 / Form QW-483 organizational certification
    pub organization_name: String,
    pub certified_by: String,
    pub lab_report_no: Option<String>,
    pub base_metal_a: PqrBaseMetal,
    pub base_metal_b: PqrBaseMetal,
    pub coupon_thickness_T_mm: f64,
    pub processes: Vec<PqrProcessRecord>,
    pub preheat_min_c: f64,
    pub interpass_max_c: Option<f64>,
    pub pwht_condition: PwhtCondition,
    pub pwht_temp_c: Option<f64>,
    pub pwht_hold_hours: Option<f64>,
    pub impact_tested: bool,
    pub impact_test_temp_c: Option<f64>,
    pub mechanical_tests_passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WpsProcessPass {
    pub layer_role: LayerRole,
    pub process: WeldingProcess,
    pub gmaw_transfer_mode: Option<GmawTransferMode>,
    pub supporting_pqr_id: String,
    pub f_number: String,
    pub a_number: Option<String>,
    pub aws_classification: String,
    pub max_deposited_thickness_mm: f64,
    pub single_pass_over_13mm: bool,
    pub shielding_gas: Option<String>,
    pub backing_gas: Option<String>,
    pub max_heat_input_kj_mm: Option<f64>,
    /// Optional BOQ split thickness; None assigns remaining joint thickness
    pub planned_deposit_mm: Option<f64>,
    pub deposition_efficiency: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WpsRecord {
    pub id: String,
    pub wps_no: String,
    pub revision: String,
    pub status: WpsStatus,
    pub supporting_pqr_ids: Vec<String>,
    pub qualified_p_number_pairs: Vec<PNumberPair>,
    pub qualified_base_thickness_mm: ThicknessRange,
    pub processes: Vec<WpsProcessPass>,
    pub preheat_min_c: f64,
    pub interpass_max_c: Option<f64>,
    pub pwht_condition: PwhtCondition,
    pub pwht_temp_min_c: Option<f64>,
    pub pwht_temp_max_c: Option<f64>,
    pub pwht_max_hold_hours: Option<f64>,
    pub impact_tested: bool,
    /// SHA-256 of originating shop library entry for staleness detection
    pub source_library_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrooveGeometry {
    pub shape: GrooveShape,
    pub groove_angle_deg: Option<f64>,
    pub bevel_angle_deg: Option<f64>,
    pub root_opening_mm: Option<f64>,
    pub root_face_mm: Option<f64>,
    /// None => auto-compute as min(item_a.t, item_b.t) - root_face_mm
    pub depth_of_prep_mm: Option<f64>,
    pub face_reinforcement_mm: Option<f64>,
    pub root_reinforcement_mm: Option<f64>,
    pub fillet_leg_mm: Option<f64>,
    pub weld_metal_density_g_cm3: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NdtRequirement {
    pub method: NdtMethod,
    pub extent_pct: f64,
    pub post_pwht: bool,
    pub acceptance_code: Option<String>,
}

```

### Forward-Compatibility Rule

Do **not** apply `#[serde(deny_unknown_fields)]` on persisted `.sc` storage structs. Use tolerant deserialization on `storage.get` / WIT `storage.get-blob` so a design saved by plugin v0.4 still opens safely in v0.3, while enforcing strict schema conformance in unit tests and external JSON imports.

### Native `weld.export` Adapter Constraints (Deferred Integration)

When bridging from SolidCraft's native 3D `weld.export` output (no ETA yet; build `weld-core` first), keep the adapter decoupled from the plugin's internal `WeldRecord` assumptions:

* **Optional fields:** Treat every field in `weld.export` that can be `null` as `Option<T>`.
* **Joined parts as a list:** Do not assume every weld joins exactly two parts. PR `#35208` is adding joined-part reporting to the weld builder, and multi-part welds (e.g., a spot weld through three sheets) require a list of part references rather than fixed `Item A` / `Item B` slots. Map down to pairwise `Item A` / `Item B` only inside code-check workflows that require two members.
* **Part-owned metallurgy:** Material spec and wall thickness belong to the joined parts/components, not the weld record; look them up from the part records.
* **Lengths (`W100`, *In testing*):** `joint_length_mm` and continuous-weld deposited length are planned under `W100`. Intermittent welds already export `deposited_length_mm`.
* **Shop vs. Field (`W102`, *In testing*):** Core stores a boolean field-weld flag, not a Shop/Field enum. Exporting it is planned under `W102`. Treat an unset/false flag as **unspecified**, not explicitly marked as a shop weld.
* **NDT methods:** Core supports `VT`, `PT`, `MT`, `UT`, and `RT` for now. Carry/parse `PAUT` and `PMI` via the exported NDT note field until core adds them.

## 5. Persistence (`storage@0.1`) & Atomic Transaction Lifecycle

### Storage Layout Inside the `.sc` Design Archive

Keep the main document small and partition large collections as `storage@0.1` blobs to avoid hitting SolidCraft's **1 MiB JSON reply limit** per command call. `runtime.data_format: 1` enables automatic migration checks (`format < plugin_format` migrates; `format > plugin_format` opens read-only):

| Storage Path (`storage@0.1`) | Access API | Contents | Typical Size | Update Frequency |
| --- | --- | --- | --- | --- |
| `data.json` | `storage.get` / `storage.set` / `storage.patch` (or WIT `storage.get-document` if > 1 MiB) | `schema_version`, `ProjectConfig` (including `fluid_service`), `groups[]`, `groove_presets[]` | < 10 KiB | Rare (project setup & sequence counter bump) |
| `blobs/components.json` | WIT `storage.get-blob` / `storage.put-blob` (`storage.delete_blob`) | `BomComponent[]` (Item A / Item B source of truth) | 5–50 KiB | Occasional (BOM edits) |
| `blobs/procedures.json` | WIT `storage.get-blob` / `storage.put-blob` (`storage.delete_blob`) | Embedded snapshot of `pqrs[]` and `wpss[]` | 10–100 KiB | Rare (library import/refresh) |
| `blobs/welds.json` | WIT `storage.get-blob` / `storage.put-blob` (`storage.delete_blob`) | `WeldRecord[]` (active, void, and repair entries) | 10–300 KiB | Frequent (every weld tag / WPS edit) |

### Host-Guest Execution & Rollback Lifecycle

1. **Instantiate Fresh Wasmtime Sandbox:** User triggers an entry (e.g., `quick-tag-weld` or `sync-weld-map`). SolidCraft checks stored grants against the manifest hash and creates a fresh Wasmtime store with fuel, memory, and call limits.

2. **Read Partitioned State via `storage@0.1`:** The guest invokes `storage.get` for `data.json` and WIT `storage.get-blob` (up to 1 MiB per call, chunked by offset) for `components.json`, `procedures.json`, and `welds.json`, deserializing them into `WeldingDocument`.

3. **Execute Pure `weld-core` Mutation & Compliance Validation:** `weld-core` applies the requested mutation (allocating the next monotonic `Joint ID`, checking `Item A`/`Item B` integrity, running ASME IX 2025 / VIII Div. 1 / B31.3 rules, and recomputing BOQ totals). Invalid inputs return structured warnings instead of trapping WASM.

4. **Persist Storage and Emit Native CAD Annotations:** The guest writes only modified state via `storage.set` / `storage.patch` (for `data.json`) and WIT `storage.put-blob` (appendable up to 1 MiB per call for `blobs/*.json`). When `sync-weld-map` runs, it calls SolidCraft's native `commands@0.2` drawing APIs to place or update native bubbles and notes.

5. **Adopt Transaction and Push Panel Data:** The guest pushes compact view-model slices via `ui.set-data` (well under the **1 MiB per-panel** / 16 MiB total retained panel cap) and returns a summary JSON reply. SolidCraft commits all storage and drawing edits atomically as one Undo step.

## 6. Declarative Native UI (`ui@0.1`, `forms@0.1`, `dialog@0.1`)

`ui-provider.describe` declares docked panels matching `runtime.ui` as data rendered with SolidCraft's native `egui` widgets. State flows in through `ui.set-data` as flat slash-path scalar `datum` updates (e.g., `/tabs/welds/0/id = text("W-001")`; no JSON arrays cross WIT), merged at most once per frame, within the **1 MiB per-panel** cap.

### Docked Panel Layout & Slash-Path Data Contract

| Slash Path (`ui.set-data`) | Native Widget Region | Purpose & UX Constraint |
| --- | --- | --- |
| `/header` | Top toolbar strip | Template badge (`Piping` / `Vessel` / `Structural`), `FluidService` or `ASME VIII` badge, compliance traffic light (`18 Valid · 2 Errors`), and 1-click **Sync Map** / **Export BOQ** buttons. |
| `/tabs/welds` | Primary filterable table | Displays `Joint ID`, `Shop/Field`, `Group`, `Item A → Item B`, `WPS`, `NDT Summary`, `Length / Dia-In`, optional `UW-3 Cat`, and Red/Green status badge. |
| `/tabs/components` | Component / BOM table | Editable `Item No.`, `Spec`, `P-No.`, `Group No.`, and `Thickness t`; editing triggers immediate re-validation of linked welds. |
| `/tabs/procedures` | WPS / PQR Qualification Matrix | Lists local PQRs (with `QW-201` certification) and WPSs with qualified thickness/P-Number ranges and stale-library indicators. |
| `/tabs/boq` | Live read-only rollup | Live summary grouped by Shop vs. Field showing Joint Count, Total Dia-Inch or Length (m), NDT totals by method, and Estimated Consumable kg by AWS class. |
| `/diagnostics` | Collapsible footer banner | Lists exact ASME IX / VIII / B31.3 clause violations (e.g., `W-004: QW-407.1 PWHT condition mismatch` or `W-007: B31.3 para. 341.3.1(a) P-No. 5A requires post-PWHT NDE`). |

### Forms & Listener Constraints

* **Quick Tag (`forms.open` + `dialog@0.1`):** Uses `dialog-provider` (via `panel-dialog-plugin` and `quick-tag-weld` with `"dialog_hook": true`) to pre-fill sticky defaults from the previous weld. Exposes at most **5 primary fields** (`Joint ID`, `Item A`, `Item B`, `Joint Type`, `Shop/Field`), keeping groove overrides, `UW-3` categories, and repair flags in a collapsed section.

* **Bulk WPS Assignment:** Selecting $N$ rows and invoking `bulk-assign-wps` opens a filtered dropdown showing qualified WPS candidates first—achieving the PRD target of **at most 3 clicks**.

* **Read-Only Event Listeners (`design@0.1`):** `runtime.listeners` supports only `"design.changed"` and `"design.links_changed"` (whole-document invalidations delivered to `on-design-changed` while the Welding panel is open). Listeners cannot mutate the design or write files, and SolidCraft does **not** emit CAD selection-click events—row selection and navigation happen via panel table/list `on-select` events or explicit command actions.

## 7. Deterministic Engines (`weld-core`)

### 7.1 ASME Section IX (2025), VIII Div. 1 & B31.3 Compliance Engine (`validator.rs`)

Validation runs deterministically in under 5 ms for 1,000 welds and returns `Vec<ValidationDiagnostic>` without mutating state.

#### Exact `Table QW-451.1` Thickness Tiers (Groove Welds)

| Test Coupon Thickness $T$ (mm) | Base Metal Qualified Min | Base Metal Qualified Max | Max Deposited Weld Metal $t$ (Note 3 Processes) |
| --- | --- | --- | --- |
| $T < 1.5$ | $T$ | $2T$ | $2t$ |
| $1.5 \le T < 10$ | $1.5\text{ mm}$ | $2T$ | $2t$ |
| $10 \le T < 19$ | $5\text{ mm}$ | $2T$ | $2t$ |
| $19 \le T < 38$ | $5\text{ mm}$ | $2T$ | $2t$ (or $2T$ if $t \ge 19\text{ mm}$) |
| $38 \le T \le 150$ | $5\text{ mm}$ | $200\text{ mm}$ | $2t$ (or $200\text{ mm}$ if $t \ge 19\text{ mm}$) |
| $T > 150$ | $5\text{ mm}$ | $1.33T$ | $2t$ (or $1.33T$ if $t \ge 19\text{ mm}$) |

#### Mandatory Validator Rules

| Check Code | Code Clause | Deterministic Rule |
| --- | --- | --- |
| `E-REF-01` | Integrity | `item_a_id`, `item_b_id`, `wps_id`, `group_id`, and all `supporting_pqr_ids` must resolve. |
| `E-PQR-01` | `QW-200.2` / `QW-201` | A `qualified` WPS requires $\ge 1$ supporting PQR with `mechanical_tests_passed == true` and non-empty `organization_name` / `certified_by`. |
| `E-MPROC-01` | `QW-200.4(b)(1)(-b)` | Combining multiple separate single-process PQRs for root + fill requires `coupon_thickness_T_mm >= 13.0` on all supporting PQRs (unless qualified in a single combined coupon under `QW-200.4(a)`). |
| `E-PNO-01` | `QW-403.11` / `QW-424.1` | Match `(item_a.p_number, item_b.p_number)` symmetrically against `qualified_p_number_pairs`. Qualifying `P-No. 15E` automatically qualifies `P-No. 5B`. |
| `E-THK-01` | `Table QW-451.1` + Exemptions | Enforce exact 6-tier `Table QW-451.1` limits. **Exemptions:** (1) `JointType::Fw` fillet welds are exempt from groove base-metal thickness limits (`QW-202.2`); (2) for dissimilar thicknesses (`QW-202.4`), the thicker member has no upper limit if $T \ge 6\text{ mm}$ (P-No. 8, 41–46, 51–54, 61–62, 81) or $T \ge 38\text{ mm}$ (all others); (3) repairs/buildup have no upper limit if $T \ge 38\text{ mm}$ (`QW-202.3`). |
| `E-PASS-01` | `QW-403.9` | If any pass has `single_pass_over_13mm == true`, cap qualified base metal thickness at $1.1T$. |
| `E-FILL-01` | `QW-404.4` / `QW-404.5` | Verify `f_number` and `a_number` against supporting PQR (`A-No. 1` and `A-No. 2` mutually qualify each other). |
| `E-GMAW-01` | `QW-409.2` / `QW-404.32` | For GMAW, transfer mode must match supporting PQR; if `ShortCircuiting` and coupon deposit $t < 13\text{ mm}$, cap max deposited thickness at $1.1t$. |
| `E-PREHEAT-01` | `QW-406.1` | WPS `preheat_min_c` must not be more than $55^\circ\text{C}$ ($100^\circ\text{F}$) below supporting PQR `preheat_min_c`. |
| `E-PWHT-01` | `QW-407.1` / `QW-407.2` | Strict equality on `PwhtCondition` enum; when `impact_test_required == true`, also verify PWHT temperature and holding-time range. |
| `E-CVN-01` | `QW-403.6` / `QW-406.3` / `QW-409.1` | When `impact_test_required == true`, require `wps.impact_tested == true`, enforce `group_number` match, set min base thickness to $\min(T, 16\text{ mm})$ (or $0.5T$ if $T \le 6\text{ mm}$), cap interpass rise at $\le 55^\circ\text{C}$, and cap heat input $\le$ PQR value (applying P-No. 8 / 21–26 / 41–49 exemptions). |
| `E-B313-NDT-01` | `ASME B31.3 para. 341.3.1(a)` | When `construction_code == ASME_B31_3` and either joined part is P-No. `3`, `4`, `5A`, `5B`, `5C`, or `15E`, require `post_pwht == true` on NDE requirements. |
| `W-B313-EXT-01` | `ASME B31.3 para. 341.4` | Warn if Piping NDT extent is below `FluidService` baseline (e.g., 5% Normal, 20% Cat. M, 100% Severe Cyclic). |
| `E-VIII-CAT-01` | `ASME VIII Div. 1 UW-3 / UW-12` | When `template_type == PressureVessel`, require `vessel_joint_category` (`A`–`F`) and `uw12_joint_type` (`1`–`8`). |
| `W-LIB-01` | Shop Drift | Non-blocking warning if `wps.source_library_hash` differs from the latest imported shop library file. |

### 7.2 Groove-Aware Multi-Process BOQ Engine (`boq.rs`)

Exclude records where `status == Void` or `exclude_from_primary_boq == true` (such as repair welds `W-001-R1`) from primary totals, reporting repairs in a separate subtotal.

For a butt weld cross-section of total area $A_{\text{total}}$ ($\text{mm}^2$), weld length $L$ ($\text{mm}$), weld metal density $\rho$ ($\text{g/cm}^3$), and pass fraction $f_i$ with process deposition efficiency $\eta_i$, the estimated consumable purchase mass $M_i$ ($\text{kg}$) for process pass $i$ is:

$$
M_i = \frac{f_i \cdot A_{\text{total}} \cdot L \cdot \rho}{10^6 \cdot \eta_i}
$$

For a Single-V groove with dynamic preparation depth $S = \min(t_A, t_B) - c$ (when `depth_of_prep_mm` is `None`), root opening $b$, groove angle $\alpha$, face reinforcement $h_f$, root reinforcement $h_r$, and cap width $W_{\text{cap}} = b + 2 S \tan(\alpha/2)$:

$$
A_{\text{total}} = b \cdot \min(t_A, t_B) + S^2 \tan\!\left(\frac{\alpha}{2}\right) + \frac{2}{3} W_{\text{cap}} h_f + \frac{2}{3} b h_r
$$

## 8. Alternatives Considered & Trade-Offs

| Decision | Chosen Design | Rejected Alternative | Why Chosen |
| --- | --- | --- | --- |
| **Storage granularity** | `data.json` (`storage.set`/`patch`) + 3 partitioned `blobs/*.json` (WIT `storage.put-blob`/`get-blob`) | Single monolithic `welding.json` | Prevents hitting SolidCraft's 1 MiB JSON reply limit on large EPC drawings and cuts serialization fuel on frequent weld edits. |
| **PWHT & Process Rules** | Typed Rust enums (`PwhtCondition`, `GmawTransferMode`, `FluidService`, `VesselJointCategory`) | Flat booleans (`pwht_required: bool`) | Mirrors exact ASME IX / VIII / B31.3 multi-state rules and prevents silent compliance bugs on Cr-Mo and toughness-tested joints. |
| **WPS/PQR ownership** | Embedded snapshot in `procedures.json` + local JSON library import with hash tracking | External live path link only | Keeps `.sc` files 100% self-contained and offline-portable when shared with clients. |
| **Drawing output** | Native SolidCraft annotations via `commands@0.2` | Custom plugin overlay only | Guarantees zero-dependency viewing when `.sc` files open without the plugin installed. |

## 9. Pre-Implementation Verification Checklist

Before handing this RFC to AI coding agents for implementation:

1. **[Verified against SolidCraft] Exact WIT & command names** verified in `crates/craft-plugin/wit/plugin.wit` (`panel-dialog-plugin`, `storage.*`, `ui.set-data`, `forms.open`, `drawing.manual_weld.{add,edit,inspect,remove}`, `drawing.note.{add,edit,delete,inspect}`, and `inspect.measure`).

2. **[Verified against SolidCraft] Native Drawing Table support:** Confirmed `drawing.table.add` currently supports only `parts_list` and `revision` kinds, locking in the v1.0 fallback (rendering the Weld Map inside the docked panel + exporting CSV/SVG table blocks or sheet notes). Native 3D `weld.*` commands are noted as a future integration point.

3. **[Locked] Pilot template for Milestone 1:** **Piping Isometric (ASME B31.3)**, backed by the 6 hand-calculated ASME IX (2025) & B31.3 golden test fixtures (`GT-01`–`GT-06` in `crates/weld-core/tests/fixtures/`, covering the `QW-200.4(b)` 13 mm coupon rule, `QW-202.2` fillet exemption, `QW-407.1` PWHT enum, GMAW short-circuiting limit, impact testing, and stale library warnings).

4. **[Confirmed upstream, `#24180#issuecomment-8089395733`] Integration sequencing & constraints:** Build pure-Rust `weld-core` first while `weld.export` additions (`#35208` joined-parts list, `W100` `joint_length_mm`, `W102` field-weld flag export) have no ETA. Re-check overlap with `W38` (filler/process/WPS library), `W55` (weld map, `@0rdnungsamt`), and `W71` (NDT planner/inspection record) before freezing `cad_bridge.rs` or native UI parity.
# ADR-0007: Native Desktop Renderer Built on egui/eframe

Status: Superseded by ADR-0008 (2026-11-29). Approved 2026-11-29 (decision 16), then withdrawn
the same day after the licence finding below; the owner chose another GUI stack. The idea of
a native renderer drawing View Models stands; egui/eframe is not used.

Date: 2026-11-28

## Context

Baseline Section 12: the Runtime is GUI-agnostic and exposes View Models; renderers draw
them. Version 1 targets one Native Desktop renderer, with no browser and no JavaScript
runtime. Section 26 lists the Native Desktop GUI as Core MVP; Section 23 sets a 20-40 MB
footprint and weak, offline hardware as the target.

The GUI is derived from the Product Vision (PRS-000), not from any example application.
PRS-000 Section 3: the primary unit is an object, not a form; applications are views over
shared objects. Section 4: the digital thread (requirement -> characteristic -> process ->
PFMEA -> Control Plan -> measurement -> 8D -> FMEA update) must be navigable as
relationships. Section 26: the GUI is object-centric rather than application-menu-centric,
following "object -> context -> layer -> isolate -> inspect", with selectable semantic layers
(Structure, Functions, Characteristics, Quality, FMEA, Controls, Measurements, Maintenance,
Live Data, Documents, History) and, later, 3D geometry as a navigation surface. Section 27:
object workspaces carry synchronized multi-layer timelines.

Correction (owner, 2026-11-29): an earlier draft named the owner's Open FMEA HTML application
as the GUI reference. Those HTML versions were examples only and are not a template the GUI
must follow. Domain rules seen there (RPN, Action Priority, 8D closing) remain valid content;
their menu-and-page layout is not a requirement.

No renderer exists. The demo application already builds its views from Query Engine
results; a toolkit-independent View Model layer is being built in the demo first (no
dependency), so that the renderer only draws it.

## Decision

1. The v1 Native Desktop renderer uses **egui** with **eframe** (immediate-mode GUI, pure
   Rust, MIT OR Apache-2.0; both compatible with GPL-2.0-only).
2. The renderer is an application-level crate (proposed `apps/open-eqms-desktop`). It
   depends on the View Model types and on nothing in the Runtime beyond what the demo uses
   today. No Runtime crate depends on egui.
3. The renderer draws View Models only. Business rules, queries and authorization stay
   where they are; the renderer never reads storage and never filters records itself
   (AGENTS.md rules 6 and 9).
4. eframe's default native backend (glow/OpenGL) is used; no web build.
5. Every new crate in `Cargo.lock` is listed in `THIRD_PARTY_NOTICES.md` in the same change.

## Consequences

- An object workspace (one object in the centre, its digital-thread context, switchable
  semantic layers, a timeline) can be drawn with little code per layer, and a 3D or
  graph view can be added later as one more panel (egui allows custom painting).
- The dependency tree grows substantially (windowing, input, OpenGL loader, fonts); exact
  list and binary size are Gate 1 deliverables, checked against the 20-40 MB target.
- Immediate-mode drawing redraws each frame; for large tables it needs row virtualisation
  (egui provides it).
- A future web or mobile renderer (deferred, Baseline Section 26) would draw the same View
  Models with another toolkit; nothing in this decision blocks that.
- The Runtime GUI Engine (Baseline Section 12: View Models resolved from package-defined
  forms, menus, tables) still needs its own SPEC. The demo's View Model layer is the
  prototype that SPEC can be grounded on.

## Licence finding (2026-11-29, Gate 1)

The claim in Decision 1 holds for egui and eframe themselves, not for the whole tree. Building
`apps/open-eqms-desktop` (eframe 0.37, `default_fonts` + `glow` only) adds 208 third-party
crates. Most are MIT, MIT OR Apache-2.0, Zlib, ISC or BSD. These are **Apache-2.0 only**:
`winit`, `glutin`, `glutin_egl_sys`, `glutin_wgl_sys`, `gl_generator` and `khronos_api` (build
scripts), and `unicode-general-category` (pulled in by `epaint`, egui's own core). `dpi` is
`Apache-2.0 AND MIT`. The bundled fonts (`epaint_default_fonts`) add OFL-1.1 and the Ubuntu
Font Licence.

The Free Software Foundation treats Apache-2.0 as incompatible with GPL-2.0-only (it is
compatible with GPL-3.0). So a distributed binary of the desktop renderer under the current
licence is not clean. Nothing has been distributed: the crate is local and uncommitted, and
`THIRD_PARTY_NOTICES.md` was not changed. The owner must choose one of: relicense (for example
GPL-2.0-or-later, so the combined work can go out under GPL-3.0), add a licence exception, or
replace the windowing stack and the Apache-only crates. Measured release binary: 8.4 MB.

## Rejected Alternatives

- **iced** — clean Elm-style architecture, but more code per screen for the same layout and a
  similar dependency size; no advantage for the object workspace and layer panels PRS-000 Section 26 describes.
- **Slint** — licensed GPL-3.0 or under its own royalty-free/commercial licences; neither
  fits a GPL-2.0-only project cleanly.
- **A web view (Tauri, Electron, embedded browser)** — Baseline Section 25: no browser or
  JavaScript runtime for v1.
- **GTK or Qt bindings** — large native system libraries, harder offline and cross-platform
  installs, C/C++ underneath.

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md` Sections 12, 23, 25, 26
- `architecture/product/PRS-000-master-product-vision.md` Sections 3, 4, 26, 27 (object-centric
  system, digital thread, object-centric GUI, multi-layer timeline)
- Work log, open decision 13 (GUI)

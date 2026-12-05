# ADR-0008: Native Desktop Renderer Built on FLTK, with an Optional HTML View

Status: Accepted. Approved by the owner 2026-11-29 ("Native FLTK, HTML optional inside the
program if the user has a browser, any browser"). Supersedes the toolkit choice of ADR-0007.

Date: 2026-11-29

## Context

Baseline Section 12: the Runtime is GUI-agnostic and exposes View Models; renderers draw
them. Version 1 targets one Native Desktop renderer, with no browser and no JavaScript
runtime required. Section 23 sets a 20-40 MB footprint and weak, offline hardware as the
target. PRS-000 Section 26 describes the GUI as an object workspace (object -> context ->
layer -> isolate -> inspect); the demo already builds that View Model (`ObjectWorkspace`).

ADR-0007 chose egui/eframe. Its Gate 1 licence check found that the eframe tree pulls in
crates that are Apache-2.0 only (`winit`, `glutin` and its `_sys` crates, `gl_generator`,
`khronos_api`, and `unicode-general-category` through egui's own `epaint`). The Free Software
Foundation treats Apache-2.0 as incompatible with GPL-2.0-only, the Open-EQMS licence. The
owner chose to replace the stack rather than relicense.

The owner also asked that the same views can be opened in a browser, as an option inside the
program, for users who have one; which browser must not matter.

## Decision

1. The v1 Native Desktop renderer uses **FLTK 1.4** (C++, GNU LGPL 2.0 with the FLTK
   exceptions, which allow static linking without making the application a derivative work)
   through the **fltk-rs** bindings (`fltk`, `fltk-sys`, MIT). C++ is an allowed language for
   the project.
2. FLTK is built from the source bundled in `fltk-sys`, with the build machine's C++ compiler
   and CMake. The `fltk-bundled` feature (prebuilt binaries downloaded at build time) is not
   used.
3. The renderer is the application crate `apps/open-eqms-desktop`. It depends on the demo
   application library and its View Models, and on nothing in the Runtime directly. No
   Runtime crate depends on FLTK.
4. The renderer draws View Models only. Business rules, queries and authorization stay where
   they are; the renderer never reads storage and never filters records (AGENTS.md rules 6
   and 9).
5. **Optional HTML view.** The View Model layer also renders to plain HTML (`render_start_html`,
   `render_workspace_html`): no scripts, no external resources, links instead of clicks. The
   desktop program offers "Open in browser". Only then does it start a read-only server that:
   - listens on `127.0.0.1` only, on a port the system assigns;
   - answers only paths that begin with a random token created at start, so other programs
     and users on the computer cannot guess the address;
   - accepts GET only, and nothing it serves changes data;
   - uses only the Rust standard library, and is polled from the window's event loop on the
     UI thread, so it shows the same application state as the window;
   - opens the address with the operating system's default browser, whatever that is. If
     none can be started, the window shows the address to open by hand.
   The window works fully without a browser, so Baseline Section 12 ("no browser required for
   v1") still holds. The HTML view is not the deferred web renderer of Baseline Section 26: it
   serves one local user and is not a network service.
6. Every new crate in `Cargo.lock`, and every C/C++ library compiled into the program, is
   listed with its licence text in `THIRD_PARTY_NOTICES.md` in the same change.

## Consequences

- Licence-clean against GPL-2.0-only: the whole tree is MIT or offers an MIT option (Rust),
  plus FLTK (LGPL with static exception), cfltk (MIT), libjpeg (IJG), libpng (libpng licence),
  zlib and nanosvg (zlib licence). Measured 2026-11-29: 15 third-party crates in `Cargo.lock`.
- Small and light: release binary 5.7 MB; the running window uses about 21 MB of memory
  (the egui prototype: 8.4 MB and about 159 MB).
- Building `apps/open-eqms-desktop` needs CMake and a C++ compiler on the build machine. On
  Windows both come with Visual Studio (for example, build from a "Developer PowerShell for
  VS", or put Visual Studio's CMake directory on `PATH`). The other crates build as before.
- FLTK draws classic widgets. The object workspace maps onto them (browsers as tables, buttons
  as thread steps and layer tabs); a 3D or graph surface (PRS-000 Section 26) would be a custom
  FLTK widget or an OpenGL window later.
- The HTML view and the window draw the same View Models, so they cannot disagree about the
  data; they can differ only in layout.
- The Runtime GUI Engine (Baseline Section 12) still needs its own SPEC; the demo's View Model
  layer remains the prototype it can be grounded on.

## Rejected Alternatives

- **egui/eframe (ADR-0007)** — Apache-2.0-only crates in the tree, as above.
- **Relicensing to GPL-2.0-or-later** — would have kept egui; the owner chose not to.
- **iced** — built on `winit`, the same Apache-2.0-only problem.
- **Slint** — GPL-3.0 or its own licences; does not fit GPL-2.0-only.
- **A raw Win32 window** — licence-clean but Windows only and much more code per screen.
- **GTK or Qt** — large system libraries, harder offline installs.
- **HTML as the only GUI** — needs a browser, against Baseline Sections 12 and 25.

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md` Sections 12, 23, 25, 26
- `architecture/product/PRS-000-master-product-vision.md` Sections 3, 4, 26, 27
- `architecture/adr/ADR-0007-native-desktop-renderer-egui.md` (superseded toolkit choice,
  licence finding)
- `THIRD_PARTY_NOTICES.md`

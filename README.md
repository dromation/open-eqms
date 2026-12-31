# Open-EQMS

Open-source quality management on your own computer: requirements, FMEA, control plan, SPC,
measurement system analysis, calibration, PPAP, claims and 8D, validations, operations,
documents and reports. Record something once, and every document and figure that needs it
reads the same record.

**Status: pre-alpha.** It is not production-ready, certified, validated or compliant, and it is
not suitable for regulated use. It helps you keep records and see gaps; it does not take the
decisions of a quality function.

## Download

| You want | Where |
|---|---|
| A package for Windows (installer or zip), Linux (`.deb` or `.tar.gz`) or macOS (`.dmg`) | [Releases](https://github.com/dromation/open-eqms/releases) |
| The source code of a release (zip or tar.gz) | the same release page |
| The latest source code | `git clone https://github.com/dromation/open-eqms` |

The packages are not signed, so Windows and macOS warn before the first start.

## Build from source

You need [Rust](https://rustup.rs), a C and C++ compiler and CMake (MSVC on Windows, gcc or
clang on Linux and macOS): the desktop window compiles FLTK and the storage provider compiles
SQLite from source. On Debian or Ubuntu also:

```sh
sudo apt-get install cmake g++ pkg-config libx11-dev libxext-dev libxft-dev libxinerama-dev \
  libxcursor-dev libxrender-dev libxfixes-dev libpango1.0-dev libgl1-mesa-dev libglu1-mesa-dev
```

Then:

```sh
cargo run --release -p open-eqms-desktop
cargo test --workspace
```

## What the program has

- A desktop window and a view of the same records in your web browser, on your computer only,
  without scripts.
- Six interface levels, from a terminal only (0) to a very friendly view (5).
- A shell (`cargo run -p open-eqms-demo -- help`) that does what the window does.
- Works offline; no account and no cloud service are needed. An external AI model can be
  connected, and the program works without one.
- A history that is kept: a wrong record is corrected, and the old entry stays.

How to use it: [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md). Packaging:
[`packaging/README.md`](packaging/README.md).

## Architecture

Open-EQMS Next Generation is the deterministic Business Runtime Platform defined by
Architecture Baseline v1.0: a native Runtime that executes declarative Content Packages while
preserving deterministic behavior, offline-first operation, auditability, localization and a
clear Runtime / Content Package / Plugin boundary.

- Authoritative architecture: `architecture/Open-EQMS_Architecture_Baseline_v1.0.md`.
- Product north star: `architecture/product/PRS-000-master-product-vision.md`. It gives product
  direction and does not authorize implementation by itself; that stays governed by the
  Baseline, approved ADRs and approved SPECs.

The Runtime crates are in `runtime/`. The application in `apps/` is a demo built on them; not
everything it does goes through the Runtime yet, and the Runtime is not finished.

The previous Python/Kivy/Lua prototype is kept under `legacy/python-kivy-prototype/` for
history. It is not the active implementation and nothing is compatible with it.

## License

Copyright (C) 2022-2026 Dromation.

Open-EQMS is free software under the GNU General Public License, version 2 only (GPL-2.0-only),
without any warranty. See `LICENSE` and `NOTICE`.

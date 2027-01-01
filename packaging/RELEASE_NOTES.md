**Pre-alpha.** Not production-ready, not certified or validated, not suitable for regulated use.
Use it to look, try and give feedback, not to keep records you depend on.

## Downloads

| System | File | What it is |
|---|---|---|
| Windows 10/11, 64-bit | `Dromation-Open-EQMS-…-windows-x64-setup.exe` | Installer |
| Windows 10/11, 64-bit | `Dromation-Open-EQMS-…-windows-x64.zip` | Unpack and run, nothing is installed |
| Linux, 64-bit (Debian, Ubuntu) | `open-eqms_…_amd64.deb` | `sudo apt install ./open-eqms_…_amd64.deb` |
| Linux, 64-bit (other) | `open-eqms-…-linux-x64.tar.gz` | Unpack and run `bin/open-eqms` |
| macOS, Apple silicon | `Open-EQMS-…-macos-arm64.dmg` or `.zip` | Drag the app into Applications |
| Any | Source code (zip, tar.gz) | Build with `cargo run --release -p open-eqms-desktop` |

The files are not signed: Windows SmartScreen and macOS Gatekeeper will warn before the first
start. The `SHA256-*.txt` files hold the checksums. The Linux and macOS packages are built
automatically and have had less trying than the Windows ones.

## What is in it

- Desktop window and a local browser view of the same records, no scripts, no cloud, no account.
- Requirements, design, FMEA, control plan, SPC, MSA, calibration, PPAP, claims and 8D,
  validations, operations, documents and PDF reports.
- Six interface levels, from a terminal only to a very friendly view.
- A Dashboard, and light and dark themes in the browser view.
- New in 0.2.1: a drawn fishbone for Ishikawa and a drawn SIPOC diagram, in the window, the browser and PDF.

These packages carry no cartoon pictures.

Copyright (C) 2022-2026 Dromation. GPL-2.0-only, without any warranty.

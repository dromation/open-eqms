# Packaging Open-EQMS (pre-alpha)

One script per platform builds the release program and wraps it, together with the
licence, third-party notices, the user guide and the **cartoon pictures**, into what a user
installs. Every script needs the Rust toolchain, CMake and a C++ compiler (fltk-rs builds
FLTK from its bundled source, ADR-0008).

| Platform | Script | Output |
|---|---|---|
| Windows x64 | `packaging/package-windows.ps1` | `.zip` (always) and `Setup.exe` (when Inno Setup `iscc` is installed) |
| Linux x64 | `packaging/package-linux.sh` | `.tar.gz` and `.deb` |
| macOS | `packaging/package-macos.sh` | `.app` inside a `.dmg` (also `.zip`) |

All outputs go to `target/installers/`.

## The cartoon pictures

The pictures are **not in this repository** (the licence of the Midjourney pictures against
GPL-2.0 is an open owner decision). Each script takes the folder of the picture pack with the
`CARTOONS_DIR` environment variable (or `-CartoonsDir` on Windows):

```
CARTOONS_DIR=/path/to/cartoons-pack ./packaging/package-linux.sh
```

Without it the installer is built without pictures and the home page simply shows no cartoon.
Set `REQUIRE_CARTOONS=1` to make the script fail instead.

Where the program finds the pictures once installed (first folder that has the picture wins):

| Layout | Folder |
|---|---|
| `OPEN_EQMS_CARTOONS` set | that folder |
| Windows zip / installer | `cartoons` beside the `.exe` |
| Linux tar.gz / `.deb` | `../share/open-eqms/cartoons` from the program, or `/usr/share/open-eqms/cartoons` |
| macOS app | `Contents/Resources/cartoons` |
| anything else | `cartoons` in the working folder |

## Where the program writes

The journal (`open-eqms-demo.journal`) and the settings (`open-eqms-desktop.settings`) are
written in the working folder. The installed launchers start the program in
`Documents/Open-EQMS` (created on first start), never inside the program folder.

## CI and releases

`.github/workflows/installers.yml` builds all three on GitHub's runners.

- Push a tag `vX.Y.Z...`: the packages are built and, when all three succeed, published as a
  pre-release with the text of `packaging/RELEASE_NOTES.md`.
- Push a branch `ci/<name>`, or run the workflow by hand from the Actions tab: the packages are
  built as workflow artifacts and nothing is published.

The picture pack is fetched from the release asset `cartoons-pack.zip` of the release tagged
`cartoons-pack` when there is one; publishing the pictures is the owner's decision. Without it
the packages have no cartoons. The installers are unsigned: Windows SmartScreen and macOS
Gatekeeper will warn until a signing certificate exists.

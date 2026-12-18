# ADR-0010: Reports as PDF files, written by the application without a library

## Status
Accepted (pre-alpha demo application).

## Context
The owner wants the application to make its own reports and PDF files: a claim report, the notice of poor quality, the minutes of the claims team, and any page as it is shown. AGENTS.md rule 17 forbids speculative dependencies; the application is deterministic and offline-first.

## Decision
- A small PDF writer (`apps/open-eqms-demo/src/pdf.rs`) with no dependency: A4, the two standard fonts Helvetica and Helvetica Bold (no font file is embedded), plain streams, no date and no random value, so the same facts give the same bytes. The letters č, ć, đ, Č, Đ get codes the Windows encoding leaves unused (a `Differences` array); š, ž and the Latin-1 letters are in the encoding already.
- The reports are View-Model-level facts rendered in `scenario/characteristics/reports.rs`: `report page|record|minutes`. They read recorded facts, store nothing and are not journaled; the command writes a file.
- The window (Container menu: *Report: ...*) writes into a `reports` folder beside the container and opens the file; the browser view offers the same as downloads (`/<token>/report/...`), still without a script.
- The Runtime is not touched.

## Consequences
- No third-party notice for a PDF library; the files are plain and diffable.
- Only the characters of Central and Western European languages print; other characters print as `?` until an embedded font is decided in a later ADR.
- No images, charts or links in a report yet; tables and text only.

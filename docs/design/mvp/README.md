# MVP design contracts (W1–W7)

Published 2026-12-11 on the owner's request ("Làm tất cả đi"), so the MVP design lives next to the code it governs.

## Status
- Every file here is a **design candidate**: NOT RUN, no code, no dependency choice. Nothing here unlocks a gate, changes Core RC1 (frozen) or touches `main`.
- `docs/product/B3_DESIGN_BASELINE_INDEX.md` stays the gate record and is not edited. The copies here are **published copies**, so their SHA-256 differs from the owner-held originals listed in that index (see "Changes" below).
- Each contract's own "Handoff" section still says "not on GitHub": that sentence is the original record of 2026-12-10 and is kept as written.
- Work plans and test lists derived from these contracts: `docs/superpowers/plans/2026-12-11-w3-…` to `…-w7-…`.

## Files
| Package | File | Subcases |
|---|---|---|
| W1 Durable project (F04) | **not here** (see below) | W1-A01… |
| W2 Native editor | **not here** (see below) | — |
| W3 Library and knowledge | `W3_LIBRARY_KNOWLEDGE_CONTRACT_v0.1.md` | W3-A01..A14 |
| W4 Optional AI and guarded proposal | `W4_OPTIONAL_AI_GUARDED_PROPOSAL_CONTRACT_v0.1.md` | W4-A01..A14 |
| W5 Basic Story Bible | `W5_BASIC_STORY_BIBLE_CONTRACT_v0.1.md` | W5-A01..A12 |
| W6 TXT/MD export and recovery | `W6_EXPORT_RECOVERY_CONTRACT_v0.1.md` | W6-A01..A15 |
| W7 MVP evidence and packaging | `W7_MVP_EVIDENCE_PACKAGING_CONTRACT_v0.1.md` | W7-A01..A12 |
| B2 findings tracker | `B2_FINDINGS_TRACKER_v0.2.md` | 16 closed, 4 open (AA03, AA04, AA05, AA08) |

## Not published yet
- **W1** (durable project contract) and **W2** (native editor contract) were written in the ChatGPT track and are held by the owner. They were not available to Claude on 2026-12-11, so they are missing here. W3–W7 cite W1 sections (for example "W1 §4") that cannot be read in this repository until W1 is added.
- B1, B4 and the PCR06 pack, which the contracts list as local inputs by SHA-256, are not published here either.

## Changes from the owner-held originals (privacy review, 2026-12-11)
Each file was read in full before publishing. No keys, passwords, personal data or third-party text were found. These small edits were made:
- The sample project name in the UI sketches (W3 §9, W5 §8) and the sample export file name (W6 §8) were replaced with "Truyện mẫu" / `Truyen-mau-DRAFT.txt`, so no working title appears in a public file.
- W7: the Vietnamese summary and finding W7-F1 described the owner's personal equipment. Both now say only that the project has no Windows 11 reference machine. The meaning for the project is unchanged.
- One line "Published copy (2026-12-11)" was added under each title, and two Markdown tables (W3 local inputs, W3 action mapping) were re-laid so they render. No requirement, decision or subcase was changed.

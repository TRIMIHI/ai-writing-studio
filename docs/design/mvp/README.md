# MVP design contracts (W1–W7)

Published 2026-12-11 on the owner's request ("Làm tất cả đi"), so the MVP design lives next to the code it governs.

## Status
- Every file here is a **design candidate**: NOT RUN, no code, no dependency choice. Nothing here unlocks a gate, changes Core RC1 (frozen) or touches `main`.
- `docs/product/B3_DESIGN_BASELINE_INDEX.md` stays the gate record and is not edited. The copies here are **published copies**, so their SHA-256 differs from the owner-held originals listed in that index (see "Changes" below).
- Each contract's own "Handoff" section still says "not on GitHub": that sentence is the original record of 2026-12-10 and is kept as written.
- Work plans and test lists derived from these contracts: `docs/superpowers/plans/2026-12-11-w1-…` to `…-w7-…`.

## Files
| Package | File | Subcases |
|---|---|---|
| W1 Durable project (F04) | `W1_DURABLE_PROJECT_CONTRACT_v0.1-reconstructed.md` (**reconstruction**) | W1-A01..A14 |
| W2 Native writing studio | `W2_NATIVE_WRITING_STUDIO_CONTRACT_v0.1-reconstructed.md` (**reconstruction**) | W2-A01..A14 |
| W3 Library and knowledge | `W3_LIBRARY_KNOWLEDGE_CONTRACT_v0.1.md` | W3-A01..A14 |
| W4 Optional AI and guarded proposal | `W4_OPTIONAL_AI_GUARDED_PROPOSAL_CONTRACT_v0.1.md` | W4-A01..A14 |
| W5 Basic Story Bible | `W5_BASIC_STORY_BIBLE_CONTRACT_v0.1.md` | W5-A01..A12 |
| W6 TXT/MD export and recovery | `W6_EXPORT_RECOVERY_CONTRACT_v0.1.md` | W6-A01..A15 |
| W7 MVP evidence and packaging | `W7_MVP_EVIDENCE_PACKAGING_CONTRACT_v0.1.md` | W7-A01..A12 |
| B2 findings tracker | `B2_FINDINGS_TRACKER_v0.2.md` | 16 closed, 4 open (AA03, AA04, AA05, AA08) |

## W1 and W2 are reconstructions
- The originals of **W1** (durable project contract) and **W2** (native editor contract) were written in the ChatGPT track and held by the owner. On 2026-12-11 the owner reported both files lost.
- Claude rebuilt both on 2026-12-11 from what this repository holds (SPECIFICATION v0.2, ARCHITECTURE v0.1, FEASIBILITY, UI02–UI04, UI11, UI12, TECHNICAL_TEST_STANDARDS F01–F04, the B3 index, the B2 tracker and every W1/W2 reference in W3–W7). Each file says so at the top and tags each statement `[src: …]` (from a named source) or `[INFERRED]` (Claude's gap-filling). Subcase IDs W1-A01, W1-A02 and W1-A09 are real (cited by B2); all other W1/W2 subcase IDs and all subcase wording are Claude's.
- W1 was cited often by W3–W7, so most of it rests on sources. W2 was hardly cited, so most of it is inferred from UI03/UI04 and F01–F03.
- The W1 SHA-256 in the B3 index belongs to the lost original; the reconstruction does not match it. The B3 index is not edited.
- If an original turns up, it replaces the reconstruction.
- B1, B4 and the PCR06 pack, which the contracts list as local inputs by SHA-256, are not published here either.

## Changes from the owner-held originals (privacy review, 2026-12-11)
Each file was read in full before publishing. No keys, passwords, personal data or third-party text were found. These small edits were made:
- The sample project name in the UI sketches (W3 §9, W5 §8) and the sample export file name (W6 §8) were replaced with "Truyện mẫu" / `Truyen-mau-DRAFT.txt`, so no working title appears in a public file.
- W7: the Vietnamese summary and finding W7-F1 described the owner's personal equipment. Both now say only that the project has no Windows 11 reference machine. The meaning for the project is unchanged.
- One line "Published copy (2026-12-11)" was added under each title, and two Markdown tables (W3 local inputs, W3 action mapping) were re-laid so they render. No requirement, decision or subcase was changed.

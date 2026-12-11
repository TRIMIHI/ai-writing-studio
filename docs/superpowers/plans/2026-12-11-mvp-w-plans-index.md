# MVP work plans W1–W7 (index)

2026-12-11 | PLANNING ONLY | NOT RUN | ZERO-COST | Author: Claude

These plans turn the design contracts in `docs/design/mvp/` into ordered tasks, each with the tests that must be written **before** its code (test first, as in Spec-Driven Development: spec → plan → tasks → tests → code → check code against spec). Nothing here authorizes implementation: every plan starts with its gate, and the owner approves each package separately.

## Order and gates
| Order | Package | Plan | Can start when |
|---|---|---|---|
| 1 | W1 durable project | `2026-12-11-w1-durable-project.md` (contract is a reconstruction) | Owner reviews the reconstructed W1; F04 direction approved |
| 2 | W2 native writing studio | `2026-12-11-w2-native-writing-studio.md` (contract is a reconstruction) | Owner reviews the reconstructed W2; W1 exists; C08/F01–F03 approved |
| 3 | W3 library and knowledge | `2026-12-11-w3-library-knowledge.md` | W1 storage exists; F10 TXT/MD direction and F07 approved |
| 4 | W4 optional AI and guarded proposal | `2026-12-11-w4-optional-ai-proposal.md` | W1 and W3 exist; F05/F06 approved (F09 only for native inference) |
| 5 | W5 basic Story Bible | `2026-12-11-w5-basic-story-bible.md` | W1 and W3 exist; F04/F07 evidence |
| 6 | W6 TXT/MD export and recovery | `2026-12-11-w6-export-recovery.md` | W1 snapshots and backups exist; F10 export direction |
| 7 | W7 MVP evidence and packaging | `2026-12-11-w7-mvp-evidence-packaging.md` | W1–W6 evidenced; G6/F14 and F13 approved |

W5 and W6 can run in parallel once W1 and W3 are in place. W4 is optional for the MVP journey (J01 step 6 records "AI unavailable" without it).

## Rules shared by every plan
- **Rust only**, edition 2024, minimum Rust 1.95, no new dependency without an F13 A01 necessity decision. Core RC1 (`src/scope.rs`, `text.rs`, `proposal.rs`, `rights.rs`, `writing.rs`) stays frozen: new code calls Core, never edits it.
- **Test first.** For each task: write the listed tests, run `cargo test` and see them fail for the right reason, write the smallest code that passes, run the full suite, commit. The Dev check workflow (`.github/workflows/dev-ci.yml`) must be green after every push.
- **Test names carry the subcase ID** (for example `w3_a05_read_only_source_is_not_searchable`), so each acceptance subcase can be traced to code. If the requirement-to-test map adopts a different convention, follow that map.
- **Denied cases assert absence of side effects**, not only the error: no file written, no grant changed, no byte sent, no manuscript change.
- **Synthetic fixtures only.** No real manuscript, private dataset, secret or licensed text in the repository, tests or logs.
- Proposed module names below are suggestions for review, not decisions.
- A subcase that needs Windows 11 desktop, real disk faults, network monitoring or a model is marked **runner-limited** or **blocked** in the plan; it is never reported as passed from a unit test alone.

# W7 MVP Evidence & Packaging — Work Plan

2026-12-11 | PLANNING ONLY | NOT RUN | ZERO-COST | Author: Claude

> **For agentic workers:** use superpowers:executing-plans or superpowers:subagent-driven-development, one task at a time, test first.

**Goal:** prove the MVP journey J01 end to end on synthetic fixtures, write one truthful evidence record per candidate build, and package a portable Windows ZIP that never touches user data.

**Spec:** `docs/design/mvp/W7_MVP_EVIDENCE_PACKAGING_CONTRACT_v0.1.md` (subcases W7-A01..A12).

**Gate before Task 1:** W1–W6 implemented with their subcases evidenced; G6/F14 screening scope approved by the owner with a cost recheck; F13 dependency, license and advisory inventory; project license decided (W7-F4) before anything is shared outside the owner. Paid code signing is out (ZERO-COST, W7-F2).

**Architecture (proposal):** an integration test crate under `tests/` that drives J01 through the public library API; an `evidence` module that builds the status table and capability statement from test results; a packaging workflow that runs only by manual dispatch after owner approval.

---

### Task 1: Status vocabulary and evidence record
**Files:** `src/evidence/mod.rs`.
- [ ] Tests: `w7_a12_only_five_statuses_allowed`; `w7_a12_any_security_or_data_loss_fail_blocks_candidate`; `w7_a12_label_never_stable`; `w7_capability_statement_built_from_status_table_only`.
- [ ] Green; commit.

### Task 2: Synthetic fixtures
- [ ] Create rights-cleared Vietnamese and English fixtures under `tests/fixtures/` (written for the project, recorded with SHA-256). No real manuscript.
- [ ] Test: `w7_fixture_hashes_match_manifest`.
- [ ] Commit.

### Task 3: J01 integration test
**Files:** `tests/j01_mvp_journey.rs`.
- [ ] Tests, one per step, in order: `w7_a02_j01_step01_offline_first_launch` … `w7_a02_j01_step10_backup_restore_to_copy`; plus `w7_a03_ids_and_content_identical_after_reopen_and_restore`; `w7_a07_out_of_mvp_features_report_unavailable`.
- [ ] Step 6 uses the W4 mock provider only, or records "AI unavailable".
- [ ] Green; commit.

### Task 4: Cross-package invariants
- [ ] Tests: `w7_no_project_data_in_app_folder`; `w7_a08_logs_hold_no_manuscript_text_prompt_or_secret`; `w7_denied_actions_leave_no_side_effect`; `w7_nothing_marked_saved_before_durable_ack`.
- [ ] W7-A11 Local-only no egress: **blocked** on hosted runners (networked, W7-F3) until egress control is verified.
- [ ] Green; commit.

### Task 5: Data location, schema and replace/remove
- [ ] Tests: `w7_a04_deleting_or_replacing_app_folder_keeps_user_data`; `w7_a05_older_build_refuses_newer_schema_project`; `w7_a05_failed_migration_keeps_original`.
- [ ] Green; commit.

### Task 6: Portable package (F14-01)
- [ ] Draft a manual-dispatch packaging workflow (owner approval before first run): build release EXE, ZIP with license/notice files, publish SHA-256 beside it. No signing, no upload outside the run.
- [ ] W7-A01 clean-machine offline run: **runner-limited** (Windows Server screening only); Windows 11 qualification **blocked** until a reference machine or volunteer exists (W7-F1).
- [ ] W7-A06 F13-01 inventory for the exact lockfile.
- [ ] W7-A09 keyboard-only and Vietnamese IME, W7-A10 performance targets: Windows 11 items **blocked**; runner numbers labeled screening only.

## Done when
Evidence record lists every applicable item with one allowed status; J01 passes on the Windows runner with screening label; nothing claims Windows 11 qualification without a Windows 11 run.

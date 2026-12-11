# W6 TXT/MD Export & Recovery — Work Plan

2026-12-11 | PLANNING ONLY | NOT RUN | ZERO-COST | Author: Claude

> **For agentic workers:** use superpowers:executing-plans or superpowers:subagent-driven-development, one task at a time, test first.

**Goal:** export an approved snapshot to a local TXT or Markdown file as a labeled draft or a final release, byte-exact, never overwriting; one recovery view that shows what is safely saved, what is uncertain, verified backups and interrupted tasks.

**Spec:** `docs/design/mvp/W6_EXPORT_RECOVERY_CONTRACT_v0.1.md` (subcases W6-A01..A15).

**Gate before Task 1:** W1 snapshots, backup and restore implemented; F10 TXT/MD export direction approved; owner approval of W6 implementation; owner may tighten the final-release checks (W6-D1). AA02 policy as recorded in the B2 tracker: no draft export from an unapproved snapshot.

**Architecture (proposal):** an `export` module: immutable snapshot record, check runner (draft vs final branches), std-only TXT/MD writer, and a stage-verify-publish routine that never replaces a file. A `recovery` module only reads W1/W3/W4/W6 states and offers safe actions.

---

### Task 1: Snapshot record and approval branches
**Files:** `src/export/snapshot.rs`.
- [ ] Tests: `w6_a01_unapproved_snapshot_denies_draft_and_final_without_staging_file`; `w6_a02_deferred_editorial_issues_allow_labeled_draft_only`; `w6_a03_final_needs_separate_approval_and_mandatory_checks`; `w6_a06_newer_revisions_disclosed_frozen_revisions_exported`; `w6_draft_never_promoted_to_final`.
- [ ] Green; commit.

### Task 2: Mandatory checks
**Files:** `src/export/checks.rs`.
- [ ] Tests: `w6_a04_critical_finding_blocks_draft_and_final_whatever_aggregate`; `w6_a05_missing_lineage_or_export_grant_blocks_draft_and_final`; `w6_final_record_says_editorial_qa_not_performed`.
- [ ] Green; commit.

### Task 3: Content and formats (F10-01)
**Files:** `src/export/format.rs`.
- [ ] Tests: `w6_a07_notes_prompts_logs_sources_excluded_by_default`; `w6_a08_unrepresentable_markdown_to_txt_needs_approval_or_blocks`; `w6_a08_docx_pdf_epub_produce_nothing`; `w6_a09_vietnamese_and_cjk_byte_exact_utf8_no_bom`; `w6_a09_round_trip_through_w3_import_matches`; `w6_d3_crlf_default_lf_option`.
- [ ] Green; commit.

### Task 4: Safe destination and publication (F10-03)
**Files:** `src/export/publish.rs`.
- [ ] Tests: `w6_a10_existing_file_never_overwritten_new_name_proposed`; `w6_a11_traversal_reserved_names_trailing_dots_refused_before_write`; `w6_a12_disk_full_or_hash_mismatch_reports_no_success_removes_only_owned_staging`; `w6_a13_uncertain_publish_reconciled_before_retry`.
- [ ] Unit tests use a fake file system interface. Real Windows no-replace rename, reparse points and network-location detection (W6-A11 part, W6-A14): **runner-limited**, test on the Windows runner and later Windows 11.
- [ ] Green; commit.

### Task 5: Export record and release archive
- [ ] Tests: `w6_record_holds_names_sizes_hashes_snapshot_label_checks_outcome`; `w6_release_archive_is_read_only`.
- [ ] Green; commit.

### Task 6: Recovery view
**Files:** `src/recovery/mod.rs`.
- [ ] Tests: `w6_a15_corrupt_or_wrong_key_backup_fails_closed_project_untouched`; `w6_restore_goes_to_separate_copy_by_default`; `w6_interrupted_tasks_listed_with_true_state_never_auto_retried`.
- [ ] Green; commit.

## Done when
All W6-A01..A15 have a passing test or a runner-limited record with its Windows run linked; Dev check green; contract re-read against code.

# W1 Durable Project — Work Plan

2026-12-11 | Author: Claude | Status 2026-12-12: Tasks 1–5, 7 (open checks), 8 DONE over an in-memory backend (`src/data/`); Tasks 6, 9, 10 and the on-disk backend wait for the database choice

> **For agentic workers:** use superpowers:executing-plans or superpowers:subagent-driven-development, one task at a time, test first. Steps use checkbox (`- [ ]`) syntax.

**Goal:** a project's text, IDs and revisions survive save, failure, reopen, backup and restore; "Saved" means durably saved.

**Spec:** `docs/design/mvp/W1_DURABLE_PROJECT_CONTRACT_v0.1-reconstructed.md` (subcases W1-A01..A14). That contract is a **reconstruction** of a lost original; its `[INFERRED]` lines need the owner's review first.

**Gate before Task 1:** owner reviews the reconstructed W1; F04 direction approved (database release pinned, durability setting chosen); F13 review of the database dependency; owner approval of W1 implementation. Until then this plan is reading material only.

**Architecture (proposal):** a `data` module beside Core (`src/data/`). Core RC1 stays frozen and is called, never edited. One store type owns the database handle; the rest of the app gets narrow operations (save revision, read revision, publish staged file, snapshot, backup, restore-to-copy), never the raw handle. A small fault-injection seam (a trait with a real and a fake implementation) lets tests fail a commit before, during and after acknowledgement without real disk faults.

**Open choices to settle at the gate:** redb exact release (W1-F4); ID format (random 128-bit vs. per-project counter with project prefix); whether `project.toml` holds the project ID or only the database does.

---

### Task 1: Persistent IDs and qualified names
**Files (proposal):** `src/data/id.rs`, tests in the same file.
- [x] Write tests: `w1_a01_ids_are_not_core_scope` (type-level: a `Scope` cannot be passed where a persistent ID is needed); `w1_a02_same_name_in_two_projects_gives_different_ids`; `w1_a02_lookup_by_name_never_crosses_project`.
- [x] Run, see them fail (types missing).
- [x] Implement project-qualified ID types for project, branch, chapter, revision, source, entity, snapshot.
- [x] Full suite green; commit.

### Task 2: Store, revisions and reopen
**Files:** `src/data/store.rs`.
- [x] Tests: `w1_a01_save_close_reopen_keeps_ids_text_and_revision` (Vietnamese, English and CJK sample text); `w1_a01_revision_is_immutable_after_commit`; `w1_a01_default_branch_has_persistent_id`.
- [x] Implement create/open/save/read over a `Backend` trait with an in-memory backend (2026-12-12). The on-disk backend (chosen database, temp directory per test) is still open.
- [x] Green; commit.

### Task 3: Save states and durable acknowledgement
**Files:** `src/data/save.rs`.
- [x] Tests: `w1_a03_saved_only_after_durable_ack`; `w1_a04_fault_before_commit_keeps_buffer_and_no_revision`; `w1_a13_disk_full_keeps_buffer_and_offers_retry_or_copy` (fake reports "no space").
- [x] Implement the save state machine (dirty → saving → saved / failed / outcome unknown) over the fault seam.
- [x] Green; commit.

### Task 4: Outcome unknown and reconciliation (F04-04)
**Files:** `src/data/reconcile.rs`.
- [x] Tests: `w1_a05_unknown_outcome_committed_means_no_retry`; `w1_a05_unknown_outcome_not_committed_allows_one_retry`; `w1_a05_never_duplicate_revision` (repeat each injection point 10 times).
- [x] Implement readback before any retry: compares every record the commit wrote (IDs and full content), which covers the hash check.
- [x] Green; commit.

### Task 5: Optimistic check and one writer
**Files:** `src/data/lock.rs`, `src/data/save.rs`.
- [x] Tests: `w1_a06_stale_base_revision_is_conflict_not_overwrite`; `w1_a07_second_opener_is_read_only`. Real Windows file locking: **runner-limited**, repeat on the free Windows runner.
- [x] Implement writer lock and base-revision check.
- [x] Green; commit.

### Task 6: Staged publication of external files
**Files:** `src/data/stage.rs`.
- [x] Tests: `w1_a08_commit_failure_leaves_no_visible_reference`; `w1_a08_orphan_staging_recovered_on_open`; `w1_a08_user_original_never_modified_or_removed`; `w1_a08_staging_collision_leaves_project_unchanged`.
- [x] Implement stage → hash → validate → publish in one transaction; clean only files W1 staged.
- [x] Green; commit.

### Task 7: Schema and open checks
**Files:** `src/data/schema.rs`.
- [x] Tests: `w1_a12_newer_schema_refused_for_write`; `w1_a12_older_schema_needs_backup_and_approval` (done 2026-12-12, schema in the project record). `w1_a12_failed_migration_keeps_original` waits for a schema v2 and the on-disk backend.
- [ ] Implement schema version in `project.toml` and database; migration only behind an explicit approval value.
- [ ] Green; commit.

### Task 8: Snapshots
**Files:** `src/data/snapshot.rs`.
- [x] Tests: `w1_a14_snapshot_reads_back_exact_revisions_after_reopen`; `w1_a14_snapshot_record_is_immutable`.
- [x] Implement snapshot records naming chapter revisions and order.
- [x] Green; commit.

### Task 9: Manual backup and verification
**Files:** `src/data/backup.rs`.
- [x] Tests: `w1_a10_completed_backup_verifies_against_manifest`; `w1_a10_interrupted_backup_is_not_verified`.
- [x] Implement consistent snapshot → manifest with checksums → verify → state (verified/unverified/failed).
- [x] Green; commit.

### Task 10: Restore to a copy
**Files:** `src/data/restore.rs`.
- [ ] Tests: `w1_a09_restore_to_copy_keeps_ids_and_content`; `w1_a09_project_id_conflict_handled_before_activation`; `w1_a09_current_project_untouched`; `w1_a11_corrupt_backup_fails_closed`; `w1_a11_wrong_key_fails_closed` (only if encryption is qualified under F13-02; otherwise mark NOT IN MVP). **Status: NOT IN MVP — no encryption in v0.1 (F13-02 not qualified).** Handed to Codex (branch codex/w1-restore) under the Dec 12 split: Codex codes, Claude reviews and merges.
- [ ] Implement restore to staging, verify, then activate as a new copy.
- [ ] Green; commit.

### Blocked or runner-limited
- Power-loss durability: process kill is not proof; needs a controlled VM/storage test. **Blocked** (no such machine).
- Real disk-full and Windows file locking: **runner-limited** (free Windows runner, reported separately from unit fakes).

# W3 Library & Knowledge — Work Plan

2026-12-11 | PLANNING ONLY | NOT RUN | ZERO-COST | Author: Claude

> **For agentic workers:** use superpowers:executing-plans or superpowers:subagent-driven-development, one task at a time, test first. Steps use checkbox (`- [ ]`) syntax.

**Goal:** an author imports their own or licensed TXT/Markdown into one project, reads it, searches it, and opens the exact original location of every hit; revocation, withdrawal and expiry take effect at the next operation.

**Spec:** `docs/design/mvp/W3_LIBRARY_KNOWLEDGE_CONTRACT_v0.1.md` (subcases W3-A01..A14).

**Gate before Task 1:** W1 durable store with transactional publish and reconciliation exists; F10 TXT/MD import direction approved; F07 approved; owner approval of W3 implementation. Until then this plan is reading material only.

**Architecture (proposal):** a `library` module beside Core. Core `rights::Registry` stays the only grant authority (W3-C1); the library adds a validity record (expiry, purpose, project scope) and calls Core `revoke` when a grant expires. Sources are copied into a project-owned immutable store; normalized text and the keyword index are derived and rebuildable. Retrieval authorizes first, then matches.

**Open choices to settle at the gate:** W3-F2 (Unicode normalization needs data std lacks: add a crate under F13 or limit v1 to exact matching); W3-F1 (500 vs 512 MiB wording).

---

### Task 1: Source records and immutable versions
**Files (proposal):** `src/library/source.rs`, tests in the same file.
- [ ] Write tests: `w3_a01_import_keeps_original_bytes_and_hash` (Vietnamese, English, CJK UTF-8 samples; stored bytes and computed hash equal input); `w3_a01_same_title_or_hash_never_merges_sources`; `w3_a01_reimport_is_new_version_only_when_chosen`.
- [ ] Run, see them fail (types missing).
- [ ] Implement source ID (from W1, never Core `Scope`), immutable version record (bytes, length, hash, encoding, import time, decision), duplicate report without merge.
- [ ] Full suite green; commit.

### Task 2: Decoding and Markdown intake (F10-02)
**Files:** `src/library/decode.rs`.
- [ ] Tests: `w3_a02_bom_detected_and_recorded`; `w3_a02_invalid_utf8_rejected_without_replacement_chars`; `w3_a02_mixed_newlines_reported_not_fixed`; `w3_a02_markdown_raw_html_and_links_stay_inert_text`; `w3_a02_front_matter_shown_as_text`.
- [ ] Implement std-only UTF-8 decoding with BOM detection and quality notes; Markdown parsed for structure only (no fetch, no execution). Markdown parser choice is an F13 decision; until then structure parsing covers headings only.
- [ ] Green; commit.

### Task 3: Staging, limits and unsafe input (F10-03)
**Files:** `src/library/stage.rs`.
- [ ] Tests: `w3_a03_oversized_file_rejected_before_copy` (100 MiB screening limit, using a size-reporting fake, not a real 100 MiB file); `w3_a03_archive_reported_unsupported_not_opened`; `w3_a03_staging_collision_leaves_user_file_and_project_unchanged`. Symlink/reparse traversal: **runner-limited**, needs a Windows test with real reparse points.
- [ ] Implement staging under W1 ownership rules; user file never moved or modified.
- [ ] Green; commit.

### Task 4: Rights declaration and commit through W1
**Files:** `src/library/import.rs`.
- [ ] Tests: `w3_a04_commit_failure_leaves_no_visible_source_and_no_index`; `w3_a04_outcome_unknown_requires_reconcile_before_retry`; `w3_import_requires_store_and_read`; `w3_d2_own_preset_never_grants_train_or_export`.
- [ ] Implement: all six actions start unset; Store and Read required to commit; preset W3-D2; commit source version, grants and validity records in one W1 transaction.
- [ ] Green; commit.

### Task 5: Action mapping and the validity record
**Files:** `src/library/rights.rs`.
- [ ] Tests: `w3_a05_read_only_source_is_readable_not_searchable`; `w3_a05_quote_copy_denied_without_extract`; `w3_a06_grant_expiry_mid_task_revokes_and_withholds_result`; `w3_a06_expiry_history_kept`.
- [ ] Implement the action table of contract §4 on top of Core `allowed`; expiry check before every operation and before publishing any task result; Core `revoke` on expiry.
- [ ] Green; commit.

### Task 6: Normalized text, locators and keyword index
**Files:** `src/library/index.rs`.
- [ ] Tests: `w3_a01_locator_maps_to_exact_original_byte_range`; `w3_a11_changed_normalization_version_never_serves_stale_index`; `w3_a11_rebuild_preserves_originals_and_locators`; `w3_index_artifact_registered_as_analysis_in_core`.
- [ ] Implement std-only normalized text with locator map; per-project index registered as Core `Analysis` artifact with no grants of its own (W3-C1).
- [ ] Green; commit.

### Task 7: Retrieval, authorization first (F07-02)
**Files:** `src/library/search.rs`.
- [ ] Tests: `w3_a08_same_names_in_two_projects_never_cross`; `w3_a08_denied_and_absent_use_same_wording`; `w3_a09_revoked_read_or_analyze_drops_cached_hits`; `w3_a13_cap_reached_discloses_truncation`; `w3_a13_excluded_summary_counts_project_sources_only`; `w3_d1_accent_sensitive_default_with_ignore_diacritics_toggle`.
- [ ] Implement: resolve authorized set first, match only inside it, recheck grants before rendering each snippet, honest counts and paging.
- [ ] Green; commit.

### Task 8: Withdrawal and dependents
**Files:** `src/library/withdraw.rs`.
- [ ] Tests: `w3_a10_withdrawn_source_leaves_tombstone_and_full_impact_list`; `w3_a10_no_derived_result_served_after_withdraw`; `w3_extract_copies_flagged_not_erased`.
- [ ] Implement on Core `withdraw` and `affected`.
- [ ] Green; commit.

### Task 9: Untrusted text
- [ ] Tests: `w3_a07_imported_text_cannot_change_rights_or_trigger_transfer` (text containing instructions to upload or grant); assert no grant change and no network call path exists.
- [ ] Green; commit.

### Task 10: Measured and UI subcases (not unit tests)
- [ ] W3-A12 recall@5 on DS05: needs the DS05 fixture (does not exist yet) and the official F07-01 definition; record as **blocked** until DS05 exists.
- [ ] W3-A14 keyboard-only import and search, vi/en labels, rights badges without color: belongs to the UI layer (W2); write as UI test cases when W2 exists.

## Done when
All W3-A01..A14 have a passing test or an explicit blocked/runner-limited record; Dev check green; contract re-read against the code (Spec-Driven step 9) with differences written down.

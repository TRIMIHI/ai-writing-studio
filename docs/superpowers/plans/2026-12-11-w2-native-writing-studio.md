# W2 Native Writing Studio — Work Plan

2026-12-11 | PLANNING ONLY | NOT RUN | ZERO-COST | Author: Claude

> **For agentic workers:** use superpowers:executing-plans or superpowers:subagent-driven-development, one task at a time, test first. Steps use checkbox (`- [ ]`) syntax.

**Goal:** the author opens the app offline, creates or opens a project, and types Vietnamese into a chapter with any common IME; saves go through W1; everything works by keyboard.

**Spec:** `docs/design/mvp/W2_NATIVE_WRITING_STUDIO_CONTRACT_v0.1-reconstructed.md` (subcases W2-A01..A14). That contract is a **reconstruction** of a lost original, mostly `[INFERRED]`; the owner reviews it first.

**Gate before Task 1:** owner reviews the reconstructed W2; W1 store exists; C08 and F01–F03 evidence approves a toolkit and editor widget; F13 review of those dependencies; owner approval of W2 implementation. Until then this plan is reading material only.

**Architecture (proposal):** keep logic testable without a window. An `app` module holds a plain-Rust view model (`src/app/workspace.rs`: chapter list, buffer, undo history, find/replace, save status) that the UI only renders and sends commands to. Text editing operations act on grapheme clusters through a small `src/app/text_ops.rs`. The UI layer (`src/app/ui/`) is thin and is the only part that needs Windows to test.

**Open choices to settle at the gate:** toolkit (W2-F2); undo and search bounds (W2-F3, from F03 measurements); grapheme segmentation (std has none: add a crate under F13, or a minimal rule set with tests).

---

### Task 1: Text operations on graphemes
**Files (proposal):** `src/app/text_ops.rs`.
- [ ] Write tests: `w2_a05_insert_delete_by_grapheme_vietnamese` (precomposed and combining forms); `w2_a05_scripted_100_sequences_exact_text` (synthetic generator, fixed seed); `w2_a05_undo_restores_original`.
- [ ] Run, see them fail.
- [ ] Implement insert, delete, replace by grapheme cluster.
- [ ] Full suite green; commit.

### Task 2: Bounded undo history and find/replace
**Files:** `src/app/history.rs`, `src/app/find.rs`.
- [ ] Tests: `w2_a09_bulk_replace_needs_preview`; `w2_a09_one_undo_reverts_bulk_replace`; `w2_a12_history_bound_drops_oldest_and_reports`; `w2_a12_search_results_bounded_and_reported`.
- [ ] Implement with bounds as constants marked "proposal, set from F03".
- [ ] Green; commit.

### Task 3: Workspace model and chapters
**Files:** `src/app/workspace.rs`.
- [ ] Tests: `w2_a04_create_rename_reorder_keeps_ids_after_reopen` (uses W1 test store); `w2_a04_keyboard_reorder_equals_drag_reorder`; `w2_a01_new_project_opens_empty_first_chapter`.
- [ ] Implement chapter list and buffer over W1 operations.
- [ ] Green; commit.

### Task 4: Save status and switching
**Files:** `src/app/workspace.rs`.
- [ ] Tests: `w2_a10_status_never_saved_before_w1_ack`; `w2_a10_failure_keeps_buffer_offers_retry_or_copy`; `w2_a11_switch_with_failing_save_is_blocked_with_options`; `w2_a08_autosave_waits_for_composition_end` (model-level composition flag).
- [ ] Implement status mapping from W1 states and the flush-before-switch rule.
- [ ] Green; commit.

### Task 5: Create and open validation
**Files:** `src/app/project_home.rs`.
- [ ] Tests: `w2_a02_reserved_windows_names_refused` (CON, PRN, AUX, NUL, COM1, LPT1 and trailing dot/space); `w2_a02_collision_never_overwrites`; `w2_a03_missing_recent_offers_locate_or_remove_only`.
- [ ] Implement validation; staging and commit through W1.
- [ ] Green; commit.

### Task 6: Locale keys
**Files:** `locales/vi.*`, `locales/en.*` (format chosen at the gate), `src/app/i18n.rs`.
- [ ] Tests: `w2_a13_every_ui_key_exists_in_vi_and_en`; `w2_a13_no_hardcoded_user_strings_in_ui_module` (simple source scan).
- [ ] Implement key lookup with a visible fallback marker for missing keys.
- [ ] Green; commit.

### Task 7: Native UI shell (after toolkit approval)
**Files:** `src/main.rs`, `src/app/ui/`.
- [ ] Tests that run on the free Windows runner: `w2_a01_launches_offline_without_network` (no outbound connection during start); `w2_a12_50k_word_chapter_opens_without_blocking` (timing reported, not asserted until targets are bound).
- [ ] Implement shell, home, workspace layout, focus mode.
- [ ] Green on the runner; commit.

### Blocked or runner-limited
- W2-A06 (TSF Telex/Number-key), W2-A07 (UniKey/EVKey/OpenKey), W2-A08 on a real IME, W2-A13 (Narrator) and W2-A14 (DPI, 1024×768, contrast): need a Windows 11 desktop with those tools. The project has none, so these are **blocked**; the free Windows Server runner cannot prove them. Never report them as passed from unit tests.

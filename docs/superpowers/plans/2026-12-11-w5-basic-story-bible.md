# W5 Basic Story Bible — Work Plan

2026-12-11 | PLANNING ONLY | NOT RUN | ZERO-COST | Author: Claude

> **For agentic workers:** use superpowers:executing-plans or superpowers:subagent-driven-development, one task at a time, test first.

**Goal:** an author records story facts with evidence, status and history; AI suggestions stay proposals until approved separately; conflicts with the approved manuscript are shown with both sides and never settled by the app.

**Spec:** `docs/design/mvp/W5_BASIC_STORY_BIBLE_CONTRACT_v0.1.md` (subcases W5-A01..A12).

**Gate before Task 1:** W1 durable store and W3 library implemented; F04/F07 evidence; owner approval of W5 implementation. Re-check against B1 P05 v0.2 if it becomes available (W5-F1).

**Architecture (proposal):** a `bible` module with one common assertion record (categories are views), evidence as references (manuscript span, W3 locator, author decision), a canon proposal record that mirrors but does not reuse Core `Proposal` (W5-C1), and a mechanical conflict check. No dependency needed.

---

### Task 1: Entities, aliases and project isolation
**Files:** `src/bible/entity.rs`.
- [ ] Tests: `w5_a04_same_names_in_two_projects_are_separate_entities`; `w5_a05_ambiguous_alias_reports_candidates_no_merge`.
- [ ] Implement entity with W1 durable ID, category, explicit versioned aliases.
- [ ] Green; commit.

### Task 2: Assertions, revisions and provenance
**Files:** `src/bible/assertion.rs`.
- [ ] Tests: `w5_a01_assertion_survives_save_and_reopen_with_same_ids_and_revision` (through W1); `w5_a02_author_decision_is_valid_provenance_without_citation`; `w5_a06_unknown_date_stays_relative_or_unknown`; `w5_protected_assertion_needs_unlock_before_edit`.
- [ ] Implement immutable revisions; author-typed assertion approved in one step with author-decision provenance.
- [ ] Green; commit.

### Task 3: Epistemic type and modality
- [ ] Tests: `w5_a03_approved_rumor_records_utterance_not_truth`.
- [ ] Green; commit.

### Task 4: Canon proposals
**Files:** `src/bible/proposal.rs`.
- [ ] Tests: `w5_a07_proposal_against_superseded_revision_blocked_no_partial_change`; `w5_a11_ai_canon_and_manuscript_change_become_two_separate_proposals`.
- [ ] Implement base-revision check at apply, explicit approval, terminal states.
- [ ] Green; commit.

### Task 5: Edit, history and rollback
- [ ] Tests: `w5_a10_rollback_creates_new_revision_history_intact`; `w5_a12_current_view_excludes_superseded_history_view_labels_it`.
- [ ] Green; commit.

### Task 6: Evidence freshness and rights
**Files:** `src/bible/evidence.rs`.
- [ ] Tests: `w5_manuscript_evidence_marked_changed_since_cited`; `w5_a08_revoked_library_evidence_hidden_assertion_flagged_no_cached_excerpt`; `w5_quote_of_library_source_needs_extract`.
- [ ] Green; commit.

### Task 7: Mechanical conflicts
**Files:** `src/bible/conflict.rs`.
- [ ] Tests: `w5_a09_manuscript_vs_bible_conflict_shows_both_sides_changes_neither`; `w5_same_subject_predicate_different_values_is_possible_conflict`; `w5_dismissal_recorded_never_relabeled_consistent`; `w5_intentional_exception_scoped_not_global`.
- [ ] Green; commit.

### Task 8: Context for W4
- [ ] Tests: `w5_ai_context_includes_only_approved_assertions_by_default`; `w5_protected_constraints_packed_first_or_request_blocked`.
- [ ] Green; commit.

## Done when
All W5-A01..A12 have a passing test; Dev check green; contract re-read against code.

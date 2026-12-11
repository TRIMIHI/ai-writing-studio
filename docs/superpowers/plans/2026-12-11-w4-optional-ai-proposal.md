# W4 Optional AI & Guarded Proposal — Work Plan

2026-12-11 | PLANNING ONLY | NOT RUN | ZERO-COST | Author: Claude

> **For agentic workers:** use superpowers:executing-plans or superpowers:subagent-driven-development, one task at a time, test first.

**Goal:** AI help that never edits the manuscript by itself: every answer is a proposal outside the text, applied only by an explicit accept at the exact base revision with unchanged rights; nothing leaves the machine in Local-only.

**Spec:** `docs/design/mvp/W4_OPTIONAL_AI_GUARDED_PROPOSAL_CONTRACT_v0.1.md` (subcases W4-A01..A14).

**Gate before Task 1:** W1 and W3 implemented; F05 (gateway, egress) and F06 (streaming) approved; F09 only if native local inference is chosen; owner picks which connection kind to qualify first (contract §12, may involve cost or hardware); owner approval of W4 implementation. All tests use **mock providers**; no real model or network call in the test suite.

**Architecture (proposal):** a `gateway` module with one typed request/result contract and one implementation per qualified connection kind; a `context` module that builds and shows the manifest; proposals created through Core `Proposal::new` with complete lineage; accept goes through Core and then W1 durable save.

---

### Task 1: Request record and context manifest
**Files:** `src/ai/request.rs`, `src/ai/manifest.rs`.
- [ ] Tests: `w4_manifest_lists_every_context_item_with_revision_or_locator`; `w4_instruction_kept_separate_from_payload`; `w4_mandatory_items_packed_first_or_request_blocked` (UC-066); `w4_library_evidence_needs_read_and_analyze`.
- [ ] Implement logical request fields of contract §4; manifest identity hash bound to consent.
- [ ] Green; commit.

### Task 2: Mock provider and capability flags (F05-01)
**Files:** `src/ai/gateway.rs`, `src/ai/mock.rs` (test-only).
- [ ] Tests: `w4_a01_mock_local_and_remote_report_model_kind_and_capabilities`; `w4_a01_unsupported_capability_disabled`.
- [ ] Implement the gateway trait only now that two implementations (mock local, mock remote) exist.
- [ ] Green; commit.

### Task 3: Privacy modes and consent (F05-02)
**Files:** `src/ai/egress.rs`.
- [ ] Tests: `w4_a02_remote_without_consent_sends_zero_bytes`; `w4_a02_consent_for_other_destination_or_manifest_rejected`; `w4_a03_local_only_blocks_unverified_local_api`; `w4_c1_source_without_destination_permission_left_out_and_listed`; `w4_consent_expires_and_any_change_needs_new_consent`.
- [ ] Implement mode table of contract §5 with a byte counter on the mock transport to prove zero bytes.
- [ ] W4-A04 (redirect, proxy, DNS rebinding, certificate failure): **runner-limited**, needs a real transport and controlled network; record blocked until F05 qualification.
- [ ] Green; commit.

### Task 4: Streaming bounds and stop (F06-01/02)
**Files:** `src/ai/stream.rs`.
- [ ] Tests: `w4_a06_split_utf8_and_malformed_events_end_with_explicit_status`; `w4_a06_oversize_stream_ends_too_large_keeps_partial_draft`; `w4_a07_three_stop_states_and_late_events_ignored`; `w4_a07_project_switch_keeps_draft_on_original_base`; `w4_f3_selection_over_8_mib_refused_early`.
- [ ] Implement F06 screening bounds as constants with a mock event source (no real timers in unit tests; time injected).
- [ ] W4-A08 queue saturation and typing latency: **runner-limited**, measured with the UI later.
- [ ] Green; commit.

### Task 5: Failure handling (F05-03)
- [ ] Tests: `w4_a05_no_model_oom_auth_failure_leave_buffer_intact_no_fallback`; `w4_retry_is_new_request_with_fresh_checks`.
- [ ] Green; commit.

### Task 6: Proposal creation with complete lineage (AA05)
**Files:** `src/ai/propose.rs`.
- [ ] Tests: `w4_a11_source_without_extract_blocks_proposal_creation`; `w4_a11_every_created_proposal_has_complete_lineage`; `w4_a11_empty_lineage_only_for_manuscript_only_context`; `w4_d3_sidebar_insert_goes_through_proposal`.
- [ ] Implement on Core `Proposal::new`; lineage = every source in the manifest, cited or not.
- [ ] Green; commit.

### Task 7: Stale and rights-changed proposals
- [ ] Tests: `w4_a09_accept_blocked_when_base_revision_moved`; `w4_a09_regenerate_or_manual_merge_offered`; `w4_a10_any_grant_change_makes_pending_proposal_stale` (AA06); `w4_a10_no_revival_after_stale`.
- [ ] Green; commit.

### Task 8: Accept and durable save (W1 integration)
- [ ] Tests: `w4_a13_save_failure_never_shows_saved_or_accepts_twice`; `w4_a13_outcome_unknown_reconciled_per_w1`.
- [ ] Implement status "Accepted, saving…" until W1 acknowledgement (addresses W4-F2).
- [ ] Green; commit.

### Task 9: Injection and canon boundary
- [ ] Tests: `w4_a12_injected_text_in_manuscript_source_or_output_has_no_effect`; `w4_a14_canon_change_in_output_offered_only_as_w5_proposal`.
- [ ] Green; commit.

## Done when
All W4-A01..A14 have a passing test or an explicit runner-limited/blocked record; no test reaches a real model or network; Dev check green; contract re-read against code.

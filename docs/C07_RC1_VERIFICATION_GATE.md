# Core RC1 Verification Gate — inert protocol v0.1
Date: 2026-12-09. Status: PREPARATION ONLY / BLOCKED / NOT RUN.
Owner authorized planning and documentation only. No workflow activation, compilation, installation, dependency download, merge main, company computer or R02A repetition. No new paid transaction initiated. Do not execute any command in this document. No executable YAML/script created; this is a design contract, not a ready-to-dispatch workflow. Exact implementation and review are a separate gate, not implied by approval of this document.
## 1. Identity and current evidence
Candidate: bf0c72767d2214b17482062977a0b8f9007c79ba; branch dev/core-c01; documentation base 64fbc5ab0f772c5f74bb62a4da95105e849a6e97. Read complete RC1 freeze record, manifest/lock, six source files for test inventory, S00 report and both existing workflow files. Nontruncated Git tree inventories show all eight candidate blobs identical on branch and candidate. Main and branch have only two workflow files, identical blobs: g1-smoke.yml d6d58b44c488579b4ad78c70a497b85249a2495f and r01-registry.yml 747aacdca24b50d53b251125e981ff2c8469482c. Both workflow_dispatch only, individual API state active (IDs 446401090 and 446408276). Collection endpoint rejected by connector; no claim of complete registered-workflow inventory beyond current trees and those two records. Neither is authorized for reuse. RC1 head-SHA run query total_count=0; not evidence of all external automation or all possible workflow SHAs.
| Frozen path | Git blob ID (connector-reported) |
|---|---|
| Cargo.toml | cd6143be71d909b421e08068c46ccce92c210f7a |
| Cargo.lock | 79fe46cf88319d0d77d1432ab75b71c7374f741b |
| src/lib.rs | b8099f17e461047b83c04f8c35bd4098f5966bc3 |
| src/scope.rs | e5bddecb2ab1da1ff8ae2890fbeba6ca37584fb0 |
| src/text.rs | 5c5e7c00ff57e5fabcc2ae023e9f23b0baa9dc2c |
| src/writing.rs | 1423cdf2afa5f24d3145e928bfabe45a29d8ea3e |
| src/rights.rs | eb30a4ab8239c25ebde0720b17bf013394dfa4c5 |
| src/proposal.rs | e922d254239086cd234d144e11d329274568cabf |
54 distinct authored test functions identified by static pattern, no ignore attribute found in six source files; not compiler-discovered test inventory. Manifest empty dependencies, edition 2024, version 0.0.0, declared rust-version 1.95, publish=false. Manually authored lock v4 root only; actual Cargo acceptance not verified.
## 2. ZERO-COST and environment gate
GitHub public policy checked 2026-12-09:
- https://docs.github.com/en/actions/concepts/billing-and-usage
- https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/choose-the-runner-for-a-job
Standard public Windows hosted runners are free under current policy; windows-2025 is listed x64, 4 CPU, 16 GB RAM, 14 GB SSD. Not a guarantee of account-specific charges or actual available disk. No larger, paid, self-hosted, Codespaces, cache, artifact, package publishing, marketplace action or third-party service. Repository currently public, unarchived, default main. No card or subscription changes. Browser list_tabs failed (originating browser context required); no account billing read capability identified. Previous owner screenshots not current evidence. BLOCKED until owner confirms current plan, metered usage and $0 hard-stop budgets (Actions and applicable products), no payment requirement, before and after any run. No changes to settings requested. Public policy eligibility is not billing verification.
S00 report: observed Windows Server 2025 build 26100, image 20261129.326.1, Rust/Cargo 1.100.1, x86_64-pc-windows-msvc, ~16 GiB RAM. Historical evidence only, not current runner inventory; SDK/linker exact versions not recorded. Proposed exact preinstalled rustc/cargo 1.100.1 host x86_64-pc-windows-msvc, capture full versions/paths/image/SDK/linker. Label windows-2025 is mutable; fail if version/host differs, do not install/update or fallback. MSRV 1.95 is separate qualification. GitHub-hosted VM only, never company computer.
## 3. Future workflow contract (not YAML, not active)
Separate new name Core RC1 Verification; one workflow_dispatch only, permissions {}, one windows-2025 job, timeout-minutes 10, no matrix, no retry, no reusable/third-party actions, no automatic triggers. Static workflow inputs/guards must bind repository, public visibility, exact reviewed workflow ref and commit, exact RC1 source SHA, first run_number and run_attempt, explicit owner approval and expiry. Do not use mutable branch HEAD as source. Run-number/attempt and concurrency guards are defense in depth, not proof of single authorization; verify dispatch actor/approved run and actual run history; no re-dispatch or re-run. Approval for preparation is not approval to register or run. GitHub manual dispatch requires workflow registration on default branch; no main change authorized now. Later registration path must be separately reviewed and approved without merging Core into main. No dispatch tool identified. Keep actual draft outside .github/workflows and non-runnable until reviewed. Before promotion, validate exact YAML schema, expressions, PowerShell syntax and monitor fixtures; if unavailable STOP. No R02A or S00/R01 reuse.
## 4. Preflight and source isolation
After separate authorization only: fresh RUNNER_TEMP root, isolated source, CARGO_HOME, CARGO_TARGET_DIR and logs; verify canonical paths, no junction/reparse traversal, no inherited workspace/Cargo config in ancestors, no preexisting outputs. Disable Git system/global config and credential helpers/hooks, prompt, LFS smudge, submodules and filters; verify HTTPS public source only, no auth tokens, no redirects to unapproved host, no secret output. Fetch only exact commit, shallow, no tags; no dependency fetch. Verify git HEAD, tree and all eight raw Git blob hashes against frozen IDs; verify working-tree bytes with no CRLF/filter transformation (hash raw bytes with git hash-object --no-filters), file set and no build.rs/config/toolchain/extra package. Source hash check before and after every stage; do not rewrite lock. Use direct preinstalled cargo/rustc paths (not auto-installing rustup proxies), exact host, linker and SDK paths verified. Allowlist environment necessary for Windows tools, explicitly remove Cargo/Rust overrides, wrappers, registry/proxy/credential variables and injected Git config; set offline, jobs=1, isolated target/home. Check no unapproved network use after source fetch; Cargo offline is not OS egress isolation. No external data, no actual AI, only synthetic tests. If safe environment cannot be established, stop before Cargo.
## 5. Resource monitor design (not implemented, not verified)
Provisional thresholds retained from RC1 freeze: 2 GiB total temporary workspace logical file bytes (includes source, Git objects, target, logs, isolated Cargo home); 4 GiB summed working set of supervised process tree; outer job timeout 10 min, internal elapsed deadline 8 min from preflight start to allow evidence/cleanup. Proposed 1 MiB total captured stdout/stderr per command, 4 MiB total emitted evidence, 64 MiB source-fetch workspace screening threshold, no dependency network transfer. These are design choices, not measured limits or hard OS quotas. Free disk preflight >= 4 GiB. Sample at most 1s intervals using preinstalled OS facilities, monotonic elapsed time, include all subprocesses (Git, Cargo, rustc, linker, tests), PID plus creation identity to avoid reuse, retain descendants even if parent exits; fail closed on missing counters, access denied, stale sample, identity ambiguity, overflow, enumeration error or reparse point. Summed working set can double-count shared pages; sampling can miss short-lived processes or spikes. Do not claim hard RAM or disk enforcement. Prefer verified OS Job Object containment if available without installs or new runtime dependencies; otherwise process-tree observation/termination is best effort and must be explicitly accepted as screening, not sandbox. No ad hoc new compiler or Add-Type compilation for monitor in this phase.
Monitor starts before fetch and before each child; stream stdout/stderr concurrently into bounded capture (avoid pipe deadlock), check limits while running, kill supervised tree on any violation, verify descendants gone; no next command if cleanup uncertain. Outer job timeout remains fallback, not substitute. Check final sample and bytes before declaring collection complete. No artifact/cache upload; emit bounded redacted logs and hashes; truncation or missing evidence means incomplete, not success. Actual monitor implementation and exact syntax review required. Negative fixture matrix before Cargo: normal child exit, nonzero exit, time threshold, workspace threshold, working-set threshold, output cap, missing counter, PID reuse/identity ambiguity, child/grandchild termination, child exits while descendant remains, reparse/scan error, log truncation. Use harmless synthetic data/processes, scaled-down thresholds, no large allocations or downloads. Fixtures are planned, not written or run; any unverified required containment/monitor behavior blocks Cargo. No extra fixture run authorized; future reviewed single job may include preflight fixtures before compilation only if separately approved.
## 6. Proposed Cargo sequence and oracle (not executed)
Each command uses verified direct cargo path, same isolated environment, exit code captured, no fallback or rerun. Explicit Windows target for compile/test, no network.
```text
cargo metadata --locked --offline --format-version 1
cargo check --locked --offline --all-targets --target x86_64-pc-windows-msvc -j 1
cargo test --locked --offline --lib --target x86_64-pc-windows-msvc -j 1 -- --test-threads=1
cargo test --locked --offline --lib --release --target x86_64-pc-windows-msvc -j 1 -- --test-threads=1
```
Metadata parse JSON, require exactly one package and workspace member, root resolve node matches root package ID, dependencies/deps empty, package name/version match, source null, lib target only, no custom-build, manifest and target paths inside isolated root. Do not use --no-deps (would suppress resolve graph). Check exit 0. Debug and Release each exit 0 and exact 54 distinct expected names each marked ok, summary 54 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out. Missing/duplicate/unexpected test, incomplete log, wrong profile/target, source/lock drift or monitor failure -> stop. No --ignore-rust-version, no lock regeneration, no test filter. Static name oracle below; runtime must confirm it. No red-green proof or MSRV proof claimed from positive tests alone.
```text
proposal::tests::foreign_project_and_registry
proposal::tests::invalid_unicode_and_size
proposal::tests::noop_accept_is_still_terminal
proposal::tests::oversized_retained_capacity_rejected
proposal::tests::preview_accept_undo_redo_once
proposal::tests::proposal_debug_omits_sensitive_fields
proposal::tests::regrant_does_not_reactivate_old_proposal
proposal::tests::reject_is_terminal
proposal::tests::revoked_source_blocks_preview_and_accept
proposal::tests::stale_even_after_undo
proposal::tests::terminal_proposals_release_payloads
proposal::tests::transitive_withdrawal_blocks_proposal
proposal::tests::unrelated_grant_invalidates_only_source_using_proposals
rights::tests::all_categories_default_deny
rights::tests::debug_omits_source_metadata_and_grant_evidence
rights::tests::independent_actions_and_revocation
rights::tests::invalid_lineage_and_duplicate_ids
rights::tests::lineage_requires_all_parents_and_no_implicit_grant
rights::tests::missing_evidence_and_unknown_denied
rights::tests::rights_revision_changes_only_for_mutations
rights::tests::saturated_revision_fails_closed
rights::tests::shared_ancestor_revocation_and_unrelated_source
rights::tests::withdrawal_traces_model_and_blocks_future_use
text::tests::all_byte_pairs_match_scalar_boundary_oracle
text::tests::insert_delete_and_noop
text::tests::invalid_ranges_preserve_bytes
text::tests::multilingual_ranges
text::tests::preserve_normalization_and_line_endings
text::tests::scalar_boundary_is_not_grapheme_boundary
writing::tests::bulk_preview_bounded
writing::tests::byte_budget_and_oversized_snapshot
writing::tests::debug_omits_titles_text_and_history
writing::tests::duplicate_titles_distinct_ids
writing::tests::empty_titles_rejected
writing::tests::empty_unknown_and_overflow_restore
writing::tests::exact_normalization_and_nonoverlap
writing::tests::failed_range_preserves_redo_and_revision
writing::tests::foreign_chapter_and_hit_rejected
writing::tests::history_entry_limit_and_chapter_isolation
writing::tests::id_overflow_preserves_state
writing::tests::invalid_organization_preserves_state
writing::tests::oversized_current_on_undo_clears_disconnected_history
writing::tests::preview_bulk_then_guarded_commit
writing::tests::range_edit_revision_and_rejection
writing::tests::redo_survives_rejected_and_noop_edits_only
writing::tests::rename_move_preserve_history_and_ids
writing::tests::replace_hit_checks_revision_and_content
writing::tests::revision_overflow_preserves_state
writing::tests::search_hard_cap_and_zero_limit
writing::tests::search_unicode_order_and_limit
writing::tests::stale_revision_preserves_text
writing::tests::undo_redo_exact_unicode_and_monotonic_revision
writing::tests::unicode_exact_and_noop
writing::tests::unknown_chapter_rejected
```
## 7. Evidence and decision
Before dispatch: current owner billing evidence, reviewed workflow/monitor SHA and exact source SHA, scope and expiry of one-run authorization, confirmed public standard runner, no cost uncertainty, no automatic triggers. Before Cargo: actual runner inventory, exact source verification, resource monitor fixtures, metadata checks. After run: run/job IDs and workflow SHA, source SHA, image and toolchain versions, complete bounded logs with exit codes and exact names, peak sampled RAM/workspace/time, unchanged raw source/lock hashes, no dependency downloads or artifact/cache upload, post-run billing evidence. A success marker only means collection complete; review actual evidence before scoped Core PASS. On any missing gate, SAFE STOP; on failure report exact stage, no retry, source changes require RC2. C08 remains blocked by separate native gate even if Core passes.
## 8. Current status and tools
Source identity verified by connector blob IDs, no independent raw hash recomputation. Current policy verified from official GitHub docs; account Billing inaccessible. No executable workflow, no monitor implementation, no YAML/schema/PowerShell validation, no independent review, no current runner/toolchain observation, no execution approval. Context7 /rust-lang/cargo master references metadata and locked/offline semantics, not pinned 1.100.1 proof. Graphify index d3bed4e stale; direct GitHub source authoritative. Superpowers evidence-first, Ponytail documentation-only to avoid premature harness work. Cognee update queued separately. No compilation, dispatch, installation, dependency download, main merge, company PC or paid transaction initiated. Do not mark PASS. Next: owner reviews this plan and provides current billing evidence; separate preparation of exact inert harness and review, then explicit authorization decision. Do not activate merely because Billing is confirmed.

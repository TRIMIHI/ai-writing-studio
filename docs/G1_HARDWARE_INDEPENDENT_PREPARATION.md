# G1 Hardware-independent preparation
2026-12-09. Owner submitted unknown environment fields; no hardware inferred. No installation, application code, fixture generation or PoC.
## Environment gate
Windows version/architecture, CPU, RAM, GPU/VRAM, free disk, virtualization and test environment unknown. G1 execution BLOCKED. Do not assume a Mac or a specific Windows machine. H1/H2/H3 remain research profiles, not minimum requirements. No cloud provisioning or paid services.
## Preparation independent of hardware
Retain G1_DEPENDENCY_DESK_AUDIT.md and G1_EXECUTION_AUTHORIZATION.md. No new dependency or version decisions. Define fixture contracts only:
- G1-UI: vi/en labels, focus order, DPI 100/150/200, light/dark/sepia contrast, narrow layout, accessibility role/name oracle. Actual Windows Narrator and DPI evidence required.
- G1-EDIT: 100 deterministic sequences covering Vietnamese NFC/NFD, CJK, emoji ZWJ, selection, undo/redo, CRLF, IME preedit/commit/cancel. Manual Telex/VNI tests separately. Preserve exact original codepoints unless explicitly normalized.
- G1-LONG: synthetic 1M-word corpus including 50k-word chapter, stable IDs, deterministic seed, expected search and reorder results. No private manuscripts.
- G1-STORE: synthetic revision IDs and hashes, save acknowledgment oracle, fault points before/during/after commit, ambiguous outcome reopen/reconcile, disk quota, corrupted backup, migration/restore to copy. At least ten repetitions per fault point; process kill not power-loss evidence.
Manifest fields: fixture ID, generator version/seed, source rights, byte size, SHA-256, expected result, platform requirements, resource ceiling, test ID. No actual fixture hashes yet.
## Execution order
F01 native shell, F02 editor, F03 long-form, F04 storage independent once audit and environment approved. No AI runtime, Cloudflare, extension SDK or OCR in G1. Standard library first; preserve accessibility and durability. Proposed thresholds unchanged: startup p95 <3s, idle working set <300MB after 60s, input-to-paint p95 <100ms, normal autosave <=5s, zero lost acknowledged revisions. Five cold launches screening only, >=30 final. No PASS without evidence.
## Next decision
When Windows becomes available, record non-sensitive hardware inventory and approve bounded acquisition/native toolchain/isolated execution separately. Until then documentation-only work may proceed; exact dependency graph, checksums, licenses, advisories, fixture generation and independent review remain pending. No further broad architecture expansion needed. F01-F14 and V01-V09 NOT RUN.

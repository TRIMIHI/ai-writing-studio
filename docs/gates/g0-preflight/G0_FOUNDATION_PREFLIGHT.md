# G0 Foundation Preflight v0.1
2026-12-09 | Desk research only. F01–F04 NOT RUN. No installation, code, downloads of executable artifacts or dependency acceptance.
## Candidate register
| Candidate | Documentation evidence | Proposed scope | Status |
|---|---|---|---|
| eframe/egui | Context7 /websites/rs_eframe_eframe; https://docs.rs/eframe/latest/eframe/ | Native shell, AccessKit, clipboard, fonts, one renderer | Exact release/MSRV/license/feature closure unresolved |
| redb | Context7 /websites/rs_redb_4_1_0_redb; https://docs.rs/redb/4.1.0/redb/ | 4.1.0 version-specific documentation candidate, immediate durable transactions | Release manifest/MSRV/license/target audit pending |
| unicode-segmentation | Context7 /websites/rs_unicode-segmentation; https://docs.rs/unicode-segmentation/latest/unicode_segmentation/ | Extended grapheme boundaries only if editor needs explicit segmentation | Exact version and necessity pending |
| Rust std | No additional crate for basic chapter-scoped buffers | F03 baseline | Toolchain version pending |
Do not infer latest release or compatible toolchain from Context7 latest pages. Pin exact release, registry checksum, source manifest, Rust version, target/features and complete transitive graph before approval to build. Inspect license files, advisories, FFI, build scripts, proc macros and assets; all A01–A07 decisions remain REVIEW REQUIRED. No claim of completed audit.
## F01 native shell
Start with one renderer candidate (wgpu/DX12 subject to version-specific verification); glow only if measured need. Retain accessibility, clipboard and font fallback; exclude unnecessary inspection/network features and framework persistence of manuscript state. Verify actual feature resolution; Context7 feature descriptions are not a lockfile. Test Windows Narrator, keyboard focus, 100/150/200% DPI, 1280x720 effective viewport, offline launch and renderer failure. No WebView. 
## F02 editor
Use native plain-text editor first, one authoritative document buffer. Preserve original Unicode bytes unless user explicitly requests normalization. Test extended grapheme navigation/deletion, combining Vietnamese accents, emoji ZWJ, CJK, CRLF, selection, undo/redo and IME preedit/commit/cancel. Grapheme segmentation alone does not prove correct IME or layout. Manual Telex/VNI and Narrator on actual Windows required. No rich-text dependency until justified.
## F03 long-form
Chapter-scoped loading, no full manuscript layout on every keystroke. Synthetic 1M-word corpus including 50k-word stress chapter; stable chapter IDs and known search oracle. Test edit/search/reorder/switch during bounded mock streaming; record input-to-paint, memory, startup and save latency. Five cold launches screening only; at least 30 for provisional p95 characterization, report raw samples and uncertainty. No performance claim before measurement.
## F04 storage
redb 4.1.0 docs describe Immediate and None durability and quick repair tradeoff. Require Immediate for acknowledged manuscript saves. One writer per project, immutable revision IDs, optimistic revision check. Ambiguous commit failure: retain edit buffer, reopen and reconcile exact revision/content before retry or acknowledging save. Test process interruption in isolated VM, disk-full, backup corruption, staged-file orphan, conflicting writer, migration and restore. Quick repair only after measured need. Do not simulate power loss destructively on host. Zero lost acknowledged saves in declared tests.
## Fixture specifications (not generated)
DS01/02: synthetic vi/en/CJK text, NFC/NFD accents, emoji/ZWJ, CRLF, expected grapheme and edit outcomes; Unicode reference version recorded.
DS03/04: deterministic seeded 1M-word project and 50k-word chapter, manifest counts, stable IDs, search expected matches.
DS10: dummy credentials, malformed metadata, constrained disposable volume, known-good and corrupted backup copies, transaction interruption schedule. No private manuscripts.
Each manifest must contain fixture ID, generator/version/seed, SHA-256, rights, expected outputs and limits. No actual fixture hashes yet.
## Environment checklist
Windows 11 x64 VM snapshot and dedicated test account; physical Windows device for IME/Narrator/GPU/latency. Record OS build, CPU, RAM, GPU/VRAM, driver, SSD/free disk, DPI/refresh, power state, toolchain/target. H1/H2/H3 research profiles are not minimum requirements. No host folders/credentials; offline by default; approve artifact sources and bounded resource budget before execution.
## Gate
Desk research complete for initial questions only. G0 execution BLOCKED: exact versions and dependency graph/audit, fixture creation, Windows environment and explicit execution permission missing. Next desk research may cover F05–F07 or resolve foundation release manifests. No PoC or production implementation authorized.

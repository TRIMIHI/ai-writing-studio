# AI Writing Studio — W7 Integrated MVP Evidence & Packaging Contract v0.1
2026-12-10 | LOCAL DESIGN CANDIDATE | NOT RUN | ZERO-COST | Author: Claude (Track B)

> Published copy (2026-12-11). See `docs/design/mvp/README.md` for what changed from the owner-held original.

> **Tóm tắt cho chủ dự án (tiếng Việt).** W7 là bước cuối của MVP: gom bằng chứng của W1–W6 thành một "hồ sơ bản dựng" và đóng gói ứng dụng. Gói đầu tiên là một file ZIP chạy ngay (portable) cho Windows 11 64-bit, không cần cài, không cần mạng. Dữ liệu truyện luôn nằm ngoài thư mục ứng dụng, nên xoá hay thay bản mới không làm mất truyện. MVP chỉ là "bản xem trước nội bộ", không bao giờ được gọi là bản ổn định (Stable). Mỗi tính năng ghi rõ một trong các trạng thái: đạt (có bằng chứng), không đạt, bị chặn, chưa chạy, hoặc chưa hỗ trợ; ứng dụng có một màn hình "Bản này làm được gì" nói đúng sự thật. Hai điểm cần biết sớm: (1) dự án chưa có máy Windows 11 thật để kiểm tra, nên bằng chứng trên Windows 11 thật đang bị chặn cho đến khi có máy hoặc người tình nguyện; máy ảo miễn phí của GitHub chỉ là Windows Server, dùng để sàng lọc; (2) chữ ký số cho Windows thường tốn tiền, nên bản xem trước sẽ chưa được ký và Windows sẽ cảnh báo khi mở.

## 1. Scope and authorities
W7 is the B4 work package "Integrated MVP evidence and packaging — all": define how the qualified W1–W6 paths are proven together, what the MVP build claims and does not claim, and how it is packaged under F13/F14. Observations, invariants and boundaries only: no Rust, build script, workflow, installer definition, signing key, dependency choice or executable PoC. No change to Core RC1, `main`, Q1 or workflows; no install, build, dispatch or cost. Every W7 item waits for W1–W6 to be implemented under their own gates, plus G6 (F14) and F13 qualification and separate owner approval. B3 HOLD: this file stays local.

Official sources read at dev `17d49ceb7c49404c1c57f30f99ef63a69db9587e` (blobs unchanged at `7120c15`):
| Source | Git blob | Relevant location |
|---|---|---|
| ROADMAP.md | 6334303e3c2c21d5a1084179c177f1c12054a40f | Phase 2 first usable studio; Phase 7 production readiness; Core First and all gates closed |
| docs/SPECIFICATION.md | 7dc3b94568e5509d0ba9976460fe5399b95b27d0 | Delivery: MVP internal usable studio, "MVP is not automatically Stable v1.0"; Windows EXE/MSI/portable, signed updates/checksums, Stable/Beta/Nightly; Done definition |
| docs/ARCHITECTURE.md | 4cfe04f591ce32434bb11cfc1725d4c272a857a8 | §7 update signature/checksum, staging, compatibility, rollback, no silent data change; §9 delivery, gates, proposed targets, no claims of passing |
| docs/G0_SECURITY_DEPLOYMENT_PREFLIGHT.md | 40b5fa1281ceb17f3c6de730758246b5b47b0033 | F13 security/privacy and license; F14 deployment/update (portable ZIP first, data outside install dir, signed manifest, no silent install, uninstall preserves data) |
| docs/TECHNICAL_TEST_STANDARDS.md | fcc43eed3b3fa9654ac6ee7f2d80a136966a96e1 | F01–F04, F10, F13-01..03, F14-01..03 |
| docs/TECHNICAL_VALIDATION_PLAN.md | 5583e5859f3ea1fcd2c6f0a3316f2fa955bd4441 | Protocol (PASS only with reproducible evidence), proposed targets, V01–V09, G6/G7 |
| docs/CLOUD_FIRST_TESTING_PLAN.md | 1b3600bc37afc810523162ab29ce9b9259b0567e | Windows Server runner screening vs deferred Windows 11 qualification; no company machine; G6/G7 rows |
| docs/ZERO_COST_DEVELOPMENT_POLICY.md | 192836f797fd38b810f219224e0bfb29e3959600 | Stop before cost; no payment integration for MVP |

Local inputs: B4 v0.1 (target journey, W7 row, stop rules), B2 v0.2, PCR04 aliases (UG01..UG18), W1 v0.1, W3–W6 v0.1. W2 contract not read here; W7 refers to W2 only through B4's W2 row.

## 2. Goals, non-goals, anti-goals
**Goals.** One integrated, reproducible proof that the B4 MVP journey works on the declared target with synthetic fixtures; a truthful record of what each build supports, does not support, and could not test; a portable Windows package that keeps user data safe across replace and removal.

**Non-goals (v0.1).** Stable, Beta or public release; MSI or installer (F14-02 later); in-app updates (F14-03 later); Windows 10, ARM64; training, vision/OCR, extensions, sync, rich formats (gated per B4, not launch requirements); paid signing, hosting or services.

**Anti-goals.** Calling the MVP Stable or "tested" beyond its evidence. A capability shown in the UI without evidence. Averaging away a security or data-loss failure. Cloud runner results presented as Windows 11 desktop results. Any package step that touches user projects. Real manuscripts, secrets or private datasets in fixtures, logs or public artifacts.

## 3. Approaches considered
| Decision | Options | Choice (Claude's call) and reason |
|---|---|---|
| First package form | (a) Portable ZIP with one EXE; (b) MSI; (c) standalone installer EXE | **(a).** F14 says portable first; no installer toolchain (WiX boundary approval) needed for MVP. |
| Updates in MVP | (a) None in-app: user replaces the unzipped folder with a newer verified ZIP; app checks project schema compatibility on open; (b) opt-in update check with signed manifest | **(a).** Signed manifest needs key custody, rotation and replay design review (F14); a manual path has no network code. (b) is required before any Beta/Stable. |
| Evidence form | (a) One release evidence record per candidate build that aggregates per-F/per-V reports and lists every item's status; (b) per-package reports only | **(a).** B4 asks for integrated evidence and "unsupported features and blockers"; a single record is what the capability screen and any future release decision read. |

## 4. Integrated scenario J01 (B4 target journey)
One scripted end-to-end scenario on synthetic, rights-cleared fixtures (Vietnamese and English), each step with effect evidence, run on a fresh machine:
1. First launch offline, no AI configured (UG01 UC-179).
2. Create project, chapter; edit with Vietnamese input.
3. Save, close, reopen: same persistent IDs, exact content and revision (W1, AA03).
4. Import an authorized TXT/MD source with explicit grants (W3).
5. Retrieve permitted evidence; a revoked source and another project's source never appear (W3, AA04).
6. Optional AI suggestion with a mock local provider only (W4); without one, the step records "AI unavailable" and the journey continues (UG03 UC-181).
7. Accept one proposal and reject another at exact revisions; a stale proposal after an edit is refused (W4, AA05, UG10 UC-188).
8. Add Story Bible assertions; approve an AI canon proposal separately; a conflict shows both sides (W5).
9. Approve a snapshot and export a labeled TXT draft; second export to the same name proposes a new name (W6).
10. Make a backup, then restore it to a copy and verify (W1/W6 recovery).

**Cross-package invariants checked across J01:** no network traffic in Local-only (only claimable where egress is actually controlled, see W7-F3); no project data in the app folder; no manuscript text, prompt or secret in logs; every denied action leaves no side effect; nothing labeled Saved, Accepted or Exported before its durable acknowledgement.

## 5. Release evidence record (per candidate build)
- **Identity**: exact commit, toolchain and target, lockfile hash, build environment, artifact names, sizes and SHA-256. A rebuild with any different hash is a different candidate.
- **Inputs**: F13-01 dependency/license/advisory inventory for that lockfile; fixture hashes and rights; reference environment (runner image or named Windows 11 machine).
- **Status table**: every applicable F and V item, every W1–W6 acceptance subcase, and J01 step, each exactly one of **PASS (evidence link)**, **FAIL**, **BLOCKED (reason)**, **NOT RUN**, **NOT IN MVP**. No other wording; no aggregate score.
- **Capability statement**: generated from the status table only; anything not PASS is shown as unavailable or limited in the app (§7).
- **Known limitations and blockers**, including environment scope ("screened on Windows Server runner only").
- **Release label**: always "MVP internal preview, not Stable". Stable/Beta/Nightly channel mapping is not decided here (W7-D1).
- **Stop rule**: any FAIL in a data-loss, rights, privacy or security item blocks the candidate; no waiver by score or other passes (Validation Plan protocol).

## 6. Portable package (F14-01 scope)
- **Content**: one ZIP containing the application EXE plus license/notice files required by F13; a separate checksum file published with it. No dev tools, runtimes or WebView required (F01/F14). Exact native runtime/linker needs are a G6 question, not assumed.
- **Data location**: projects, backups, exports, logs and settings live outside the unzipped folder, in a per-user location or a folder the user chooses on first run; the app shows where. A "portable data" mode (data beside the EXE) is not in MVP (W7-D3).
- **Replace and remove**: deleting or replacing the app folder never touches user data. Opening a project written by a newer schema is refused with a clear message; no silent downgrade; any migration keeps the original until the migrated copy is verified (F04, F14).
- **Integrity**: the user is told to compare the published SHA-256 before running. Without code signing this only detects accidental corruption, not a swapped download from the same source (W7-F2).
- **No network on first run**, no telemetry, no automatic update check.

## 7. Capability screen (UI, Impeccable)
```
Bản này làm được gì — MVP internal preview 0.1 (not Stable)      build 3f2a…  ·  screened: Windows Server runner
 ✓ Projects, chapters, save and reopen            ✓ TXT / Markdown import and export
 ✓ Library search (keyword)                        ⚠ AI: no provider qualified — writing works without AI
 ✓ Story Bible (basic)                             ✗ DOCX / PDF / EPUB · training · OCR · extensions · sync
 ⚠ Windows 11 desktop: not yet tested             ⚠ Not code-signed: Windows may warn when opening
 [Evidence record]   [Where my data is]   [Create support report…]
```
Content comes only from the release evidence record. Unsupported features never produce fake output (UG12 UC-190, EP28 UC-176). Support report: local preview, redaction, saved as a file for the user to share; nothing uploaded (UG18 UC-196). Keyboard reachable; vi/en; status in words, not color alone.

## 8. V01–V09 scope for MVP
| V | MVP scope (W package) | Out of MVP (recorded NOT IN MVP) |
|---|---|---|
| V01 | Onboarding offline, create/open, recovery (W1/W2/W6) | — |
| V02 | Proposal accept/reject/stale, consent (W4) | Remote provider until qualified |
| V03 | Rights lineage, withdrawal, untrusted text as data (W3/W4) | Formats beyond TXT/MD, OCR |
| V04 | Approved assertions and explicit conflicts (W5) | Branch, merge, sharing |
| V05 | — | Datasets, training, model rollback |
| V06 | Critical findings and export snapshot (W6) | Seven-layer QA |
| V07 | — | Extensions |
| V08 | Backup, restore copy, diagnostics redaction (W1/W6/W7); encryption only if F13-02 qualified, otherwise no encryption claim | Sync conflicts |
| V09 | UI states, accessibility, vi/en for MVP screens (W2–W7) | Screens of out-of-MVP features |

## 9. Acceptance matrix (12 proposed subcases, all NOT RUN)
Labels are planning aids, not additions to the 218 UC catalog.
| ID | Official requirement / alias | Future observation |
|---|---|---|
| W7-A01 | F14-01; UG01 / UC-179; F01-01 | Portable ZIP runs offline on a clean machine without dev tools; project created and written without AI |
| W7-A02 | V01–V04, V06, V08; B4 journey | J01 passes all 10 steps with effect evidence and the cross-package invariants |
| W7-A03 | AA03; F04-01 | Persistent IDs and content identical after reopen and after restore-to-copy; stale proposals cannot cross project or reopen |
| W7-A04 | F14 data preservation | Deleting or replacing the app folder leaves projects, backups and exports unchanged |
| W7-A05 | F04-02; F14 schema rule | Older build refuses a newer-schema project; failed migration preserves the original |
| W7-A06 | F13-01 | Complete dependency/license/advisory inventory for the exact lockfile; unresolved incompatible license or high/critical advisory blocks the candidate |
| W7-A07 | UG12 / UC-190; EP28 / UC-176 | Every NOT IN MVP feature shows as unavailable; no fake output or capability claim |
| W7-A08 | UG18 / UC-196; V08; F13 | Support report previewed and redacted locally, never uploaded; no secrets or manuscript text in logs |
| W7-A09 | UG17 / UC-195; V09; F01-02; F02-02 | Keyboard-only and Vietnamese IME through J01; vi/en labels; empty, error and permission states |
| W7-A10 | Validation Plan proposed targets | Startup, input latency, idle memory, autosave and zero lost acknowledged saves measured; runner numbers labeled screening only |
| W7-A11 | V03; UG04 / UC-182; UG05 / UC-183 | Local-only J01 shows no egress where egress control is verified; otherwise the item is BLOCKED, not PASS |
| W7-A12 | Validation Plan protocol; Specification "MVP is not automatically Stable" | Evidence record lists every applicable item with one allowed status; label never Stable; any security or data-loss FAIL blocks |

## 10. Execution gate
Nothing runs now. Future order: W1–W6 implemented and their subcases evidenced under their own gates; G6 F14 screening on the free public Windows Server runner only after owner approval of exact scope, cost recheck and audited inputs (Cloud-first plan); native toolchain/linker boundary approval; F13-01 inventory; then J01. Windows 11 desktop items stay BLOCKED until a reference machine exists. No dependency or API claims are made here, so Context7 was not consulted.

## 11. Choices made and open items
Claude's calls: approaches in §3; J01 composition; five allowed statuses; capability screen generated from evidence; data outside the app folder; no network on first run.
- **W7-D1** Channel naming for the MVP preview (Nightly, a separate "preview" label, or none) is the owner's call; until then the label is "MVP internal preview, not Stable".
- **W7-D2** Who may receive an MVP preview (owner only, named volunteers) is the owner's call; public distribution needs the license decision and complete F13 first.
- **W7-D3** Portable data mode deferred.
- **W7-F1** No Windows 11 reference machine is available to the project, and the free runner is Windows Server, not Windows 11. Windows 11 desktop evidence (rendering, IME, Narrator, DPI, SmartScreen, real disk) is BLOCKED until a reference machine or an approved volunteer exists. The MVP can reach "screened" but not "qualified on Windows 11".
- **W7-F2** Authenticode signing usually needs a paid certificate (ZERO-COST conflict); a free route is not researched here. Unsigned previews trigger Windows warnings and checksums alone do not prove origin.
- **W7-F3** Hosted runners are networked; Local-only "no egress" cannot be claimed from runner evidence without verified controls (Cloud-first plan step 4).
- **W7-F4** Project license remains undecided; a public release cannot be prepared until it is.

B2's 20 findings stay OPEN.

## 12. Handoff
W7 v0.1 completes the B4 W1–W7 design set at local-candidate level (W1, W2 by ChatGPT; W3–W7 by Claude). All are B3 HOLD, NOT RUN, not on GitHub. Next steps need owner decisions, not more design: B3 official sync, Track A MR03 static check (tools absent here), W0/Q1 gates. Core RC1 FROZEN, Q1 LOCKED / NOT RUN / NO PASS, F01–F14 NOT RUN, 218 UC NOT RUN. No build, install, dispatch, Core or `main` change, or paid work.

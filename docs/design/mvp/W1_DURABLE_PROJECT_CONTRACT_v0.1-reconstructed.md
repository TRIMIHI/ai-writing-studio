# AI Writing Studio — W1 Durable Project Contract v0.1 (reconstructed)

> **RECONSTRUCTION, NOT THE ORIGINAL.** The original `AWS_W1_F04_DURABLE_PROJECT_CONTRACT_v0.1.md` (written in the ChatGPT track, SHA-256 `09641a3b2ea15a72bee7e068cc7d5bb5b3a7e38e505242e8ce39e33a846a3afc` in `docs/product/B3_DESIGN_BASELINE_INDEX.md`) was lost by 2026-12-11. Claude rebuilt this file on 2026-12-11 from what the repository still holds. Its SHA-256 will not match the index. If the original turns up, the original wins and this file is replaced.
>
> **How to read the tags.** `[src: …]` means the statement is taken from a named file and section in this repository. `[INFERRED]` means Claude wrote it to fill a gap: it is consistent with the sources but no source says it. Subcase IDs W1-A01, W1-A02 and W1-A09 are cited by other files, but none of them states the original wording, so every subcase text below is `[INFERRED]` even where the ID is real.

> **Tóm tắt cho chủ dự án (tiếng Việt).** Bản gốc W1 do ChatGPT viết đã bị mất. Đây là bản Claude dựng lại từ tài liệu còn trong repo. W1 mô tả cách dự án lưu truyện một cách chắc chắn: chỉ báo "Đã lưu" khi dữ liệu thật sự đã ghi xuống đĩa; nếu lưu lỗi hoặc không rõ kết quả thì giữ nguyên chữ anh đang gõ và kiểm tra lại trước khi thử lưu lần nữa; mỗi chương, nguồn, nhân vật có mã cố định không đổi khi đóng mở lại hay khôi phục; sao lưu thủ công có kiểm tra; khôi phục luôn ra một bản sao riêng, không đè lên dự án đang dùng. Chỗ nào ghi `[src: …]` là lấy từ tài liệu có sẵn; chỗ nào ghi `[INFERRED]` là Claude suy ra để lấp chỗ trống, anh nên xem lại những chỗ đó.

## 1. Scope and authorities
W1 is the B4 work package for F04: the durable project store that W3–W7 build on. It specifies observations, invariants and boundaries, not Rust source, tables or a chosen database. [INFERRED: the opening wording; the role is from W3 §4–5, W4 §7, W5 §§3–5, W6 §7, W7 §3.]

Authorities, in order: SPECIFICATION v0.2 (Data, Operations), ARCHITECTURE v0.1 §§3–4 and §6, FEASIBILITY §2, TECHNICAL_TEST_STANDARDS F04-01..04, TECHNICAL_VALIDATION_PLAN (F04 row, V01, V08), UI03 (Open/import, Manage), UI04 (States and safety), UI11. Core RC1 is frozen and is called, never edited. [src: those files; the list itself is INFERRED.]

Findings W1 carries: AA03 (durable IDs separate from process-local Core scope), AA05 (durable acknowledgement before "Saved"), PCR01-08 (qualified names). [src: B2 tracker rows AA03, AA05, PCR01-08; B3 index]

## 2. Goals, non-goals, anti-goals
- **Goals.** Zero lost acknowledged revisions. No silent overwrite. Stable IDs that survive save, reopen, backup and restore. One writable authority per project. Verified backups and restore to a copy. [src: TECHNICAL_TEST_STANDARDS F04 pass line; ARCHITECTURE §3]
- **Non-goals (v0.1).** Sync, scheduled backups, encryption unless F13-02 qualifies it, branching and merge beyond a persistent branch identity, the `.awsp` package. [src: SPECIFICATION Delivery "later" list; W6 §2 "scheduled backups beyond W1's manual backup"; W7 V08 row "encryption only if F13-02 qualified"] [INFERRED: grouping them as W1 non-goals]
- **Anti-goals.** "Saved" shown before durable acknowledgement. A blind retry after an outcome-unknown commit. Two writable authorities (database plus editable files). A restore that writes over the open project. Deleting an original the user imported. [src: UI04 States; ARCHITECTURE §3; F04-04; UI03 Manage; W4 §2 anti-goals]

## 3. Approaches considered (storage)
| Question | Options | Choice |
|---|---|---|
| Authoritative store | (a) embedded transactional database; (b) plain files per chapter; (c) server database | **(a).** Plain files make multi-record transactions hard; a server database is unnecessary. [src: FEASIBILITY §2] |
| Database candidate | redb (pure Rust) or SQLite/rusqlite (native C, needs separate approval) | **redb is the research candidate, not a selection.** Exact release re-pinned at audit; SQLite only as fallback under the native boundary. [src: ARCHITECTURE §3 owner decision 2026-12-10; FEASIBILITY §2] |
| Durability setting for acknowledged saves | — | Proposed test setting: Immediate durability plus two-phase commit. [src: FEASIBILITY §2] |
| Backup format | copy of the database file vs. consistent snapshot with manifest | **Snapshot with manifest and checksums.** [src: ARCHITECTURE §3] |

## 4. Identity, layout and snapshots (§2–§3 as cited)
### 4.1 Persistent identity (cited as "W1 §2")
- Every durable entity (project, story node/chapter, revision, branch, source, Bible entity, export snapshot) has a stable logical ID created by the W1 store. It is never a Core `Scope` or any other process-local counter. [src: W3 §4 "stable logical ID owned by the W1 durable store, never Core Scope"; W5 §3; B2 AA03; ARCHITECTURE §3 "Stable IDs"]
- IDs are qualified by project: the same display name or title in two projects is two different entities, and nothing global is keyed by name. [src: B2 PCR01-08 "Qualified names, not global labels", B3 index "W1/W3/W5 scoped IDs"; W5 §3 UC-053] [INFERRED: "nothing global is keyed by name"]
- The MVP has one branch per project, but that branch already has a persistent branch ID, so later branching does not rewrite existing revisions. [src: W5-F2 "alternate timelines need W1 persistent branch identity first (AA03)"] [INFERRED: one branch in MVP]
- Revisions are immutable once committed; each records project, branch, parent revision, timestamp and schema version. [src: ARCHITECTURE §3 "immutable revisions", "project/branch/revision scope; timestamps and schema versions"]
- Duplicating a project gives the copy a new project ID; restoring to a copy follows §6.3. [src: UI03 Manage "duplicate new project ID"]

### 4.2 Project folder (cited as "W1 §3")
`project.toml` (non-secret metadata, schema version), `project.db` (authoritative), `sources/` (immutable originals), `assets/`, `indexes/` (rebuildable), `exports/`, `backups/` (quick recovery only; independent external backups still needed). `datasets/` exists in the architecture but is out of MVP scope. [src: ARCHITECTURE §3] [INFERRED: datasets out of MVP]

### 4.3 Snapshots (cited as "W1 §3" by W6)
- A snapshot is an immutable record naming exact revisions (chapter revisions and their order). W6 approves and exports snapshots; W1 only stores them durably and lets them be read back and integrity-checked. [src: W6 §3 option (a), W6 D1 check (1) "every chapter revision readable and integrity-verified from W1"] [INFERRED: division of roles]
- Backups are built from a consistent snapshot of the database, never from a live file copy. [src: ARCHITECTURE §3 "Backups use consistent snapshots"; "no live DB copying"]

## 5. Save, publication and reconciliation (§4 as cited)
### 5.1 Save states (AA05 boundary)
- Editing goes: local buffer → debounced save (proposed ≤5 s, not measured) → revision transaction with optimistic base-revision check → durable acknowledgement → affected indexes invalidated. [src: ARCHITECTURE §4 Edit; SPECIFICATION benchmarks]
- The UI states are: dirty, saving, saved, save failed, save outcome unknown, read-only, conflict. "Saved" appears only after durable acknowledgement. [src: UI04 States "dirty/saving/saved/error … conflict", "Saved only after durable acknowledgement"] [INFERRED: "save outcome unknown" as its own visible state, taken from W6 §7 "save outcome unknown items from W1"]
- W4 accept: "Accepted, saving…" until W1 acknowledges, then "Saved". [src: W4 §7.3]

### 5.2 Failure
On failure (IO error, disk full, permission denied, conflict) the dirty buffer is kept, "Saved" is not shown, and the user is offered retry or save to a safe copy. Nothing is re-accepted and no duplicate revision is created. [src: UI04 "keep dirty buffer on failure and offer retry/safe copy"; W4 §7.3 and W4-A13 "never call accept again", "no second accept or duplicate revision"]

### 5.3 Outcome unknown (F04-04)
If the commit returns an error with unknown durability, W1 reopens and reads back, compares revision IDs and hashes, and only then decides: already committed (mark saved, no retry) or not committed (offer retry). There is no blind retry. [src: TECHNICAL_TEST_STANDARDS F04-04; SPECIFICATION "no blind side-effect retry"; W3 §5 step 5]

### 5.4 One writer, conflicts
One writer per project. A second opener gets read-only or is refused; a stale base revision yields a conflict, never a silent overwrite. [src: ARCHITECTURE §3 "optimistic revision check, one writer per project"; §4 Open project; F04-01 "concurrent writer/read-only"]

### 5.5 Transactional publication of external files (used by W3)
External bytes are first written to a project-owned staging location, hashed, validated, then referenced in one transaction together with their records. Staging names never collide with existing files; a collision leaves the user's file and the project unchanged. Orphan staging files are recovered or cleaned on open; only files W1 itself staged may be removed, and originals are never silently deleted. [src: ARCHITECTURE §3 "Stage external files, validate hash, publish references transactionally; recover orphan staging files, never silently delete originals"; UI03 Create "cleanup only owned staging files"; W3 §5 steps 2 and 5; W3-A03] [INFERRED: exact collision rule wording]

### 5.6 Open and schema
Open validates path and schema, takes the writer lock or opens read-only, runs an integrity and recovery check, then loads. A newer schema is never written; an older one needs a backup and explicit migration approval, and a failed migration keeps the original intact. [src: ARCHITECTURE §4 Open project; UI03 Open/import; F04-02 "failed migration preserves original"]

## 6. Backup and restore (§5 as cited)
### 6.1 Manual backup
MVP backup is manual, to a destination the user picks (independent of the project folder). It writes a snapshot, a manifest and checksums, then verifies them. [src: ARCHITECTURE §3; UI03 Manage "Backup to independent destination"; W6 §2 "W1's manual backup"]
### 6.2 Verification state
Each backup is **verified**, **unverified** or **failed**. An interrupted backup is never shown as verified. [src: W6 §7 "verification state (verified, unverified, failed)"; F04-02 "interrupted backup"] [INFERRED: "never shown as verified"]
### 6.3 Restore
Restore always goes to a new copy at a separate location by default, is staged and verified before activation, keeps the current project untouched, and handles identity conflicts (two projects with the same project ID) before the copy is opened. A corrupt backup or wrong key fails closed. A lost encryption key may be unrecoverable, and the UI says so. [src: W6 §7 Backups; UI03 Manage; UI11; ARCHITECTURE §3 "restore to staging then verify"; F04-03] Restored content keeps its persistent IDs and revisions. [src: W7-A03 "Persistent IDs and content identical after reopen and after restore-to-copy"]

## 7. Acceptance matrix (14 proposed subcases, all NOT RUN)
All subcase wording is `[INFERRED]`. IDs W1-A01, W1-A02 and W1-A09 are real (cited by B2 AA03 and PCR01-08); the others were numbered by Claude.

| ID | Trace | Observation |
|---|---|---|
| W1-A01 | F04-01; AA03; J01 step 3 | Create project and chapter, type, save, close, reopen: same project, branch, chapter and revision IDs, exact text |
| W1-A02 | PCR01-08; AA03 | Two projects with the same chapter or entity names: IDs differ, nothing resolves across projects by name |
| W1-A03 | AA05; UI04 | "Saved" appears only after durable acknowledgement; before it the state is "saving" |
| W1-A04 | F04-02 | Fault before commit: buffer kept, no "Saved", no partial revision visible after reopen |
| W1-A05 | F04-04 | Error with unknown durability: reopen/readback reconciles; committed → no retry; not committed → one retry; never a duplicate revision |
| W1-A06 | ARCH §3 | Save against a stale base revision: conflict reported, nothing overwritten |
| W1-A07 | F04-01 | Second writer opens read-only or is refused; the first writer's saves are unaffected |
| W1-A08 | F04-02; W3-A03/A04 | Staged external file: commit failure leaves no visible reference; orphan staging recovered on open; the user's original never touched |
| W1-A09 | AA03; W7-A03; F04-03 | Backup then restore to a copy: same entity and revision IDs and content; project-ID conflict handled before activation; current project untouched |
| W1-A10 | F04-02; V08 | Interrupted backup is not "verified"; a completed backup verifies against its manifest |
| W1-A11 | F04-03 | Corrupt backup or wrong key: restore fails closed, current project unchanged |
| W1-A12 | F04-02; UI03 | Newer schema refused for write; older schema needs backup and approval; failed migration leaves the original intact |
| W1-A13 | F04-02; UI04 | Disk full or permission denied during save: buffer kept, actionable error, retry or safe copy offered |
| W1-A14 | W6 §3 | A snapshot record reads back the exact revisions it names after reopen and after restore |

**Runner limits.** Process kill is not proof of power-loss durability; that needs a separate controlled VM/storage test. Real disk-full and Windows file locking need a Windows machine or the free Windows runner; unit tests use fakes and are reported as unit evidence only. [src: F04 line in TECHNICAL_TEST_STANDARDS] Each injection point repeated ≥10 times initially. [src: same]

## 8. Choices and open items
- **W1-F1** The original W1 is lost; every `[INFERRED]` line above needs the owner's review before W1 becomes an implementation gate.
- **W1-F2** Core RC1 `accept` is in-memory only (W4-F2); W1 integration must make edit, revision and decision durable together before "Saved". [src: W4-F2]
- **W1-F3** Durable accepted-proposal lineage is needed for W6 final-release rights checks (W6-F1, P19). W1 stores it; W4 produces it. [src: W6-F1]
- **W1-F4** redb release, durability setting and fault-injection harness are F04/F13 gate decisions, not taken here.

## 9. Handoff
Reconstructed design candidate, NOT RUN, no code, no dependency chosen. Core RC1 frozen; `main` untouched; Q1 not unlocked. Work plan: `docs/superpowers/plans/2026-12-11-w1-durable-project.md`.

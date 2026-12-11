# AI Writing Studio — W5 Basic Story Bible Contract v0.1
2026-12-10 | LOCAL DESIGN CANDIDATE | NOT RUN | ZERO-COST | Author: Claude (Track B)

> Published copy (2026-12-11). See `docs/design/mvp/README.md` for what changed from the owner-held original.

> **Tóm tắt cho chủ dự án (tiếng Việt).** W5 mô tả Story Bible cơ bản: nơi anh ghi các sự thật của truyện (nhân vật, địa điểm, vật phẩm, quy tắc thế giới, sự kiện), mỗi điều có bằng chứng (đoạn trong bản thảo, đoạn trong tài liệu nguồn, hoặc "tác giả quyết định") và trạng thái rõ ràng (đề xuất, đã duyệt, bị từ chối, đã thay thế). Điều anh tự gõ được coi là quyết định của tác giả. Điều AI gợi ý chỉ là đề xuất, phải duyệt riêng. Khi bản thảo và Story Bible mâu thuẫn, phần mềm hiện cả hai và để anh quyết, không tự chọn bên nào. Chưa có đồ thị quan hệ, dòng thời gian nâng cao hay nhánh truyện; những thứ đó để sau. Viết được mà không cần AI.

## 1. Scope and authorities
W5 is the B4 work package "Basic Story Bible": explicit author assertions with evidence, status and history; conflict reporting between approved manuscript and approved Bible; usable without AI. AI suggestions arrive only through W4 and need a separate canon approval. This document specifies observations, invariants and boundaries, not Rust source, tables, a rule language, a graph store or an executable PoC. No change to Core RC1, `main`, Q1 or workflows; no install, build or dispatch. Implementation waits for W1 (durable authority), W3 (library evidence), F04/F07 evidence, V04 scope, F13 review and separate approval; F05/F06 only for the AI-suggestion path. B3 HOLD: this file stays local.

Official sources read at dev `17d49ceb7c49404c1c57f30f99ef63a69db9587e` (blobs unchanged at `b2ae859`):
| Source | Git blob | Relevant location |
|---|---|---|
| docs/ARCHITECTURE.md | 4cfe04f591ce32434bb11cfc1725d4c272a857a8 | §2 writing owns Story Bible, knowledge owns evidence; §3 logical entities, stable IDs, evidence references immutable source version, approved Bible vs approved manuscript conflicts surfaced, epistemic type distinct from approval; §4 canon proposals separate from manuscript edits; §5 temporary assumptions noncanonical; §7 canon outside preapproved rules needs approval |
| docs/SPECIFICATION.md | 7dc3b94568e5509d0ba9976460fe5399b95b27d0 | Knowledge (facts/inferences/hypotheses/unknown separate from approval; approved Story Bible canonical; conflicts reported); Writing (Story Bible categories; AI proposes, user approves canon); MVP "basic Story Bible" |
| docs/ui/UI07_KNOWLEDGE_STORY_BIBLE.md | 3b5e06cb9090016bb238c500482ea0328041b6fd | List-first facts; detail with source, branch, revision, status; proposed/unverified/temporary/approved/rejected distinct; approve/edit/reject with impact preview; conflicts reported, neither wins; MVP basic facts and retrieval |
| docs/ui/UI04_WRITING_WORKSPACE.md | 2cf91bc251544983885a1d5c3d465554207f3d3e | Story Bible updates need separate approval; Story Bible facts with provenance/status in the right panel |
| docs/TECHNICAL_VALIDATION_PLAN.md | 5583e5859f3ea1fcd2c6f0a3316f2fa955bd4441 | V04 canon/branch/merge/continuity, explicit conflict and sharing |

Local inputs: B4 v0.1 (W5 row: SB17, SB05, LD04), B2 v0.2 (AA01 MVP constraint; PCR01-05/06 dispositions), PCR06 §§3–4, PCR02 §§2–7, P05 v0.1 §§1–7 and SB cases, PCR04 aliases, W1/W3/W4 v0.1. **Not read:** the B1 revision pack (P05 v0.2). Where B1 changed P05 wording, this contract follows the B2 and PCR06 dispositions instead (PCR01-01: possession gap is "possible", not confirmed; PCR01-05: preauthorization bounded; PCR01-06: author decision is valid provenance). If B1 wording differs materially, W5 must be re-checked.

## 2. Goals, non-goals, anti-goals
**Goals.** An author can create entities and assertions by hand, attach evidence, see status and history, search the Bible, and see conflicts with the approved manuscript. AI-suggested facts appear as proposals and change nothing until approved. Bible content is project-scoped and isolated.

**Non-goals (v0.1, per AA01 and PCR06 "basic approved facts with provenance and conflicts").** Automatic fact extraction; NLP contradiction detection (P06 continuity is later); relationship graph; temporal reasoning or calendars; alternate timelines, Creative Sandbox and branch merge; shared universe across projects; executable world-rule language; style profiles; training data.

**Anti-goals.** A rumor, note or AI output becoming canon by being recorded. Approval implying truth of an embedded claim. Two entities merged because they share a name. Silent priority between manuscript and Bible. Destructive edits of approved history. Evidence from a revoked source shown through the Bible. A second writable copy of the manuscript.

## 3. Approaches considered
| Decision | Options | Choice (Claude's call) and reason |
|---|---|---|
| Authority location | (a) Bible records in the W1 authoritative project database; (b) separate Bible files (for example Markdown) edited directly; (c) annotations inside manuscript text | **(a).** One writable authority per project (Architecture §3, W1). (b) creates a second writable authority; (c) mixes canon decisions into prose revisions. Neutral export belongs to W6. |
| Record shape | (a) One common assertion record with category tags as views; (b) separate typed record kinds per category | **(a).** P05 §2: categories are views over common assertions; one review and history mechanism instead of ten (Ponytail). A small suggested predicate vocabulary per category keeps entry easy. |
| Conflict detection in MVP | (a) Author-flagged conflicts plus mechanical checks (same subject and predicate with different approved values; cited manuscript span changed); (b) AI or NLP contradiction detection | **(a).** (b) needs W4 plus F07/P06 qualification and risks false confidence. Mechanical checks are explainable and offline. |

## 4. Logical records (not a schema)
- **Entity**: stable ID (W1 durable, never Core `Scope`), category (character, place, faction, item, event, world rule, plot thread, other), display name, aliases. Aliases are explicit, versioned, author-confirmed. Same name in another project is a different entity (UC-053, UC-197). An unresolved alias is reported with candidates, never merged (UC-061).
- **Assertion** (P05 §3 reduced for MVP): stable ID and immutable revision; subject entity; predicate (suggested or custom label); value (text, or reference to another entity); story validity (optional, as relative bounds such as "after event X", or unknown; no invented dates, UC-062); evidence list; epistemic type (stated, inferred, hypothesis, unknown) with modality (observed, reported utterance, belief, intention); approval state (proposed, approved, rejected, superseded); protected flag; provenance (author decision, W4 proposal ID and model, or import review); scope (project, branch "main" only in MVP).
- **Evidence** is a reference, not a copy: a manuscript span (chapter, revision, byte range), a W3 library locator, or an **author decision record** (who, when, reason), which is valid provenance without a manuscript citation (LD04 / UC-200, PCR01-06). Storing a quoted excerpt of a library source inside the Bible requires Read and Extract on that source (W3 mapping); a bare locator requires Read only to display.
- **Finding** (for conflicts): the two sides with exact revisions, classification from PCR02 §6 (CONFIRMED_CONFLICT, POSSIBLE_CONFLICT, EVIDENCE_GAP, INTENTIONAL_EXCEPTION, NO_CONFLICT, NOT_VERIFIED), severity, decision and rationale. Dismissing is recorded as such, never relabeled "consistent".
- **Canon proposal**: base assertion revision (or "new"), candidate, evidence, source of the suggestion. This mirrors Core's manuscript `Proposal` pattern (base check at apply, explicit approval, terminal state) but is a separate record, because Core `Proposal` only edits chapter text. Whether to share code with Core is an implementation decision after approval (W5-C1).

## 5. Lifecycle
1. **Author entry.** An assertion typed by the author is created as approved with author-decision provenance in one step, because entering it is the author's decision. The UI still shows its evidence state ("no manuscript evidence") rather than implying the manuscript supports it.
2. **Suggestions** from W4 output, review notes or library analysis enter as proposals. Approval is a separate explicit action per proposal, with before/after, evidence, affected chapters list (where cited) and base revision. If the base assertion changed, apply is blocked; review or rebase manually (UC-063). AI suggesting a canon change together with a manuscript edit yields two separate proposals with separate approvals (UC-212).
3. **Edit** of an approved assertion creates a new revision; the old one becomes superseded and stays in history. Rollback creates a new revision equal to an earlier one, never deletes (UC-068). Protected assertions need an explicit unlock before edit.
4. **Rumor and belief**: a reported utterance or character belief is stored with that modality; approving the record approves "this was said/believed", not the claim's truth (UC-003, UC-199).
5. **Preauthorization**: none in v0.1. Any later standing rule must be explicit, scoped by operation, resource, revision, destination and expiry, revocable, and never cover protected or conflicting changes (PCR01-05, AA07).
6. **Durability**: approvals and edits are acknowledged only after W1 durable commit; outcome-unknown follows W1 reconciliation.

## 6. Evidence freshness, rights and conflicts
- **Manuscript evidence** binds to a chapter revision. When that chapter changes, the app compares the cited span's text at the old revision with the current text. If the exact text no longer exists, the evidence is marked "changed since cited" and the assertion shows "needs review". No assertion changes automatically.
- **Library evidence** follows W3: rights are rechecked at display; if Read is revoked, expired or the source is withdrawn, the evidence is hidden with a reason, the assertion stays (it may also rest on author decision) and is flagged for review; no cached excerpt is shown (UC-064).
- **Mechanical conflicts**: two approved assertions with the same subject and predicate and different values, with overlapping or unknown validity, produce a POSSIBLE_CONFLICT finding. Author-flagged conflicts between manuscript and Bible use the same finding record. Both sides are shown with exact sources; the app never chooses (UC-065, UC-005). An intentional exception is recorded with scope and rationale, not by disabling the check globally.
- **Current versus history**: default views and AI context use current approved revisions; superseded evidence and assertions remain in history and are excluded from current answers (UC-009).

## 7. Retrieval and use by AI (W4 boundary)
Bible search is project-scoped, authorization-first like W3. For W4 context, only approved assertions are included by default, each with its evidence references; proposed, rejected and superseded items are excluded unless the author picks them explicitly and they are labeled as such. Protected assertions selected as must-keep constraints are packed first; if they do not fit, the request is narrowed or blocked (UC-066). Bible content sent to a remote destination follows W4 consent; library evidence inside it also needs the W4-C1 destination permission.

## 8. UI behavior (refines UI07/UI04; Impeccable)
```
Story Bible — Project "Truyện mẫu"       [+ Entity] [Search…]  Filter: category · status · evidence
 Linh (character)                      3 approved · 1 proposed · 1 needs review
   ✓ cannot swim         author decision 2026-12-10
   ✓ holds iron key      until event A03 · ch.1 rev 17 (changed since cited) ⚠ needs review
   ? swims to island     proposed by AI (W4 #12) · conflicts with "cannot swim"  [Review]
 Conflicts (1): manuscript ch.5 rev 22 ↔ Bible "cannot swim"   [Open both]
```
Entity page groups: approved facts, history, evidence, conflicts, proposals. States: empty Bible, loading, stale evidence, evidence hidden by rights, ambiguous alias, conflict open, proposal stale, read-only project. Status in words and symbols, never color alone; keyboard reachable; vi/en labels; character knowledge kept separate from reader knowledge (P05 §7).

## 9. Acceptance matrix (12 proposed subcases, all NOT RUN)
Labels are planning aids, not additions to the 218 UC catalog. Future tests pin synthetic projects (for example P01/P05 fixtures, rights recorded), expected records and revisions, and assert absence of forbidden mutations.
| ID | Official requirement / alias | Future observation |
|---|---|---|
| W5-A01 | F04 via W1; UI07 | Author creates entity and assertion, saves, reopens: same IDs, revision, provenance |
| W5-A02 | LD04 / UC-200; PCR01-06 | Author-decision assertion without citation: valid provenance, no invented citation |
| W5-A03 | SB02 / UC-003; LD03 / UC-199 | Rumor stored as reported utterance: approving the record does not establish the claim |
| W5-A04 | SB05 / UC-053; LD01 / UC-197; V04 | Same names in two projects: separate entities, no cross-project result or count |
| W5-A05 | SB13 / UC-061 | Ambiguous alias: candidates shown, no merge |
| W5-A06 | SB14 / UC-062 | Unknown date: relative bounds or unknown, no invented calendar date |
| W5-A07 | SB15 / UC-063 | Proposal against superseded assertion revision: apply blocked, no partial change |
| W5-A08 | SB16 / UC-064; LD15 / UC-208 | Library evidence revoked: excerpt hidden, assertion flagged, no cached disclosure |
| W5-A09 | SB17 / UC-065; SB04 / UC-005 | Approved manuscript vs approved Bible conflict: both shown with exact sources; neither changes |
| W5-A10 | SB20 / UC-068 | Rollback: new revision, history intact, dependent findings re-evaluated |
| W5-A11 | FD-T05 / UC-212; UI04 | AI output with canon change and manuscript edit: two separate proposals and approvals |
| W5-A12 | SB03 / UC-009; F07-02 | Current query excludes superseded evidence; historical view shows it labeled |

F04/F07 official tests and V04 remain; P06 continuity cases are out of scope for W5 v0.1.

## 10. Candidates and execution gate
No dependency is chosen; W5 needs no library beyond W1 storage and W3 retrieval. No Context7 lookup was needed because no library API is referenced. Implementation requires W1, W3, F04/F07 evidence, F13 review, synthetic fixtures with recorded rights and separate approval. Nothing runs now.

## 11. Choices made and open items
Claude's calls: approaches in §3; author-typed assertions approved in one step with author-decision provenance; no preauthorization rules in v0.1; branch "main" only; evidence stored as references, quotes need Extract; mechanical conflict rule (same subject and predicate, different approved values).
- **W5-C1** Canon proposals mirror but do not reuse Core `Proposal` (which only edits chapter text); code sharing decided at implementation.
- **W5-F1** B1's P05 v0.2 was not read; W5 relies on the B2/PCR06 dispositions for PCR01-01/05/06.
- **W5-F2** Core has no branch concept; alternate timelines need W1 persistent branch identity first (AA03).

B2's 20 findings stay OPEN; W5 closes none.

## 12. Handoff
W5 v0.1 is a local design candidate, B3 HOLD, not on GitHub. Next per B4: W6 (local TXT/MD export and recovery integration). Core RC1 FROZEN, Q1 LOCKED / NOT RUN / NO PASS, F04/F07 NOT RUN, 218 UC NOT RUN. No build, install, model call, dispatch, Core or `main` change, or paid work.

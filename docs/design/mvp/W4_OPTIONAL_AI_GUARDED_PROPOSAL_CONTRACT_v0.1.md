# AI Writing Studio — W4 Optional AI & Guarded Proposal Contract v0.1
2026-12-10 | LOCAL DESIGN CANDIDATE | NOT RUN | ZERO-COST | Author: Claude (Track B)

> Published copy (2026-12-11). See `docs/design/mvp/README.md` for what changed from the owner-held original.

> **Tóm tắt cho chủ dự án (tiếng Việt).** W4 mô tả cách AI giúp viết mà không bao giờ tự sửa bản thảo: AI chỉ trả về một "đề xuất" nằm ngoài bản thảo, anh xem bản gốc và bản đề xuất cạnh nhau, rồi tự bấm chấp nhận hoặc từ chối. Nếu bản thảo hay quyền đã đổi trong lúc chờ, đề xuất không được áp dụng. Mặc định của dự án là chỉ chạy trên máy (Local-only): không gửi gì ra ngoài. Muốn dùng AI trên mạng thì phải bật chế độ riêng và đồng ý cho từng lần gửi, sau khi xem rõ gửi gì, gửi đi đâu. Không có AI, trình soạn thảo vẫn dùng bình thường. W4 không chọn model hay nhà cung cấp nào; chọn cái nào kiểm định trước là quyết định của anh sau này (mục 12).

## 1. Scope and authorities
W4 is the B4 work package "Optional AI + guarded proposal": an author may ask a configured model for help, the answer becomes a proposal outside the manuscript, and only an explicit accept at the exact base revision changes text. This document specifies observations, invariants and boundaries, not Rust source, API calls, provider protocols, a model, a runtime or an executable PoC. No change to Core RC1, `main`, Q1 or any workflow; no installation, build, model download, network call or dispatch. Implementation waits for W1 (durable save), W3 (authorized evidence), F05/F06 gateway and streaming evidence, F09 hardware evidence for any native local inference, F13 review, C08 native integration, and separate approval. No provider, model or runtime is selected here (B4). B3 official sync is HOLD, so this file stays local.

Official sources read at dev `17d49ceb7c49404c1c57f30f99ef63a69db9587e` (blobs unchanged at `28c670f`):
| Source | Git blob | Relevant location |
|---|---|---|
| docs/ARCHITECTURE.md | 4cfe04f591ce32434bb11cfc1725d4c272a857a8 | §2 UI never calls providers directly, provider interface only for multiple implementations; §4 AI writing workflow; §5 gateway request fields, no silent remote fallback, Local-only denies egress, transfer preview and recheck, secrets OS-backed, retrieved content untrusted; §6 bounded tasks, no automatic repeat of external side effects; §7 mandatory approvals cannot be bypassed by mode |
| docs/SPECIFICATION.md | 7dc3b94568e5509d0ba9976460fe5399b95b27d0 | AI requirements, Automation, Data privacy modes, MVP "local AI and compatible remote API, sidebar/inline AI" |
| docs/ui/UI04_WRITING_WORKSPACE.md | 2cf91bc251544983885a1d5c3d465554207f3d3e | AI workflow: draft outside canonical text, preview/diff, one undoable revision after base check, stale never silently applies, AI unavailable leaves editor usable, suggestions not canon |
| docs/ui/UI05_AI_ASSISTANT_MODEL_MANAGER.md | fbe180b3bb46f70893dec71d6fd551e7f493af37 | Connection kinds, connection test without manuscript, masked OS-backed secrets, permission preview, failure states, MVP scope |
| docs/G0_AI_KNOWLEDGE_PREFLIGHT.md | 319a1c3d141741fdb697f5403c17fee5e5714979 | F05 gateway and egress; F06 streaming bounds and cancellation semantics |
| docs/TECHNICAL_TEST_STANDARDS.md | fcc43eed3b3fa9654ac6ee7f2d80a136966a96e1 | F05-01..03, F06-01..03, F09-03 |
| docs/TECHNICAL_VALIDATION_PLAN.md | 5583e5859f3ea1fcd2c6f0a3316f2fa955bd4441 | V02 proposal accept/reject/undo/stale/consent; V03 prompt injection |
| src/proposal.rs (RC1) | e922d254239086cd234d144e11d329274568cabf | Non-cloneable proposal; complete lineage supplied by caller; Read+Analyze+Extract for every source; base revision and registry-wide rights revision recheck; trusted UI approval; terminal payload release |
| src/writing.rs (RC1) | 1423cdf2afa5f24d3145e928bfabe45a29d8ea3e | `HISTORY_BYTES = 8 MiB` bounds proposal before+after; `edit_range` |

Local inputs: B4 v0.1 (W4 row, AA05), B2 v0.2 (AA05, AA06, AA07), W1 v0.1 (§4 AA05 boundary, save states), W3 v0.1 (`2e8293de3d9eac243da7430582f94c7b982cb5131d748d4e4f9d1429f21672f1`, action mapping and retrieval), PCR02 §7, PCR04 aliases, P05 §6, P10 §§1, 3, 6. The W2 native editor contract was not used; W4 relies on official UI04 for editor behavior.

## 2. Goals, non-goals, anti-goals
**Goals.** Sidebar (brainstorm, outline, question) and inline (rewrite, expand, shorten, dialogue, continue on a selection or at the cursor) requests produce reviewable proposals. The author sees the actual model, connection kind, destination, context sources and budget before anything runs. Accept applies one undoable revision only if the base revision and rights are unchanged. Writing never depends on AI being available.

**Non-goals (v0.1).** Choosing a provider, model or runtime; model download or registry beyond what UI05 already states; tool calling or agents; embeddings; training or learning from edits; Story Bible or canon updates (W5); multi-chapter or multi-range atomic edits; standing remote-transfer grants; automatic retries.

**Anti-goals.** Any byte leaving the machine in Local-only. Silent fallback to another model, connection kind or destination. AI output entering the manuscript without an explicit accept. A proposal applied to a revision it was not generated against. Retrieved or generated text acting as an instruction. "Saved" shown before W1 durable acknowledgement. Licensed source text sent to a remote destination its rights record does not allow.

## 3. Approaches considered
| Decision | Options | Choice (Claude's call) and reason |
|---|---|---|
| Where output lands | (a) Always a Core Proposal outside the manuscript; (b) write directly into the manuscript and rely on undo | **(a).** UI04 requires the draft outside canonical text; Core C06 already enforces base revision and rights at accept. Undo is not consent. |
| Gateway shape | (a) One typed gateway request/result contract with capability flags, one implementation per qualified connection kind; (b) generic plugin interface for arbitrary providers now | **(a).** Architecture §2 allows a provider interface only when multiple implementations exist; no speculative abstraction (Ponytail). |
| Remote source transfer | (a) Library-layer per-source destination permission, separate from Core `Export`, plus per-dispatch consent; (b) treat Core `Export` as permission to send to a provider; (c) never send library sources remotely | **(a).** (b) would let a file-export grant authorize third-party transfer. (c) is safe but removes a spec feature for sources the author owns. Core has no destination concept (RC1 P18), so the library layer adds it without a Core change. |

## 4. Gateway request and result contract
**Request record** (logical, not a type): session; project; branch; chapter and exact base revision; selection byte range (or cursor); task kind; the author's instruction kept separate from all payload; context manifest; model identity and version; connection kind (native local, compatible local API, remote API); destination; project privacy mode; token budget and reserved output; authority refs (grants checked, consent decision if any); cancellation handle; request expiry.

**Context manifest** lists every item that will enter the model input: manuscript excerpts (chapter, revision, byte range) and library evidence (W3 locators with source version). It is shown to the author before dispatch and its identity is bound to the consent. Rules:
- Library evidence requires the W3 grants for its use: Read and Analyze to enter any context; Read, Analyze and Extract if the task can produce a manuscript proposal (Core will deny otherwise).
- Remote dispatch additionally requires, for every library source in the manifest, a library-layer transfer permission naming that destination (W4-C1). Sources without it are left out and listed as "not sent: no permission for this destination".
- Budget: mandatory items (the selection, author's locks or must-keep notes) are packed first. If they do not fit, the request is narrowed or blocked with an explanation; nothing mandatory is dropped silently (UC-066).
- Every payload item is marked as quoted data. Nothing inside it can change the task, the destination, rights or the tool set (there are no tools in v0.1).

**Result**: a draft stream bound to the request ID, then a terminal status: completed, stopped by author (partial), failed (reason class: unavailable, out of memory, auth, rate limit, timeout, malformed stream, too large, denied), or cancelled. Output is untrusted text.

## 5. Privacy modes and egress
| Mode | Native local inference | Compatible local API | Remote API |
|---|---|---|---|
| Local-only (project default) | Allowed only if F05/F09 qualification shows no egress | Unavailable unless runtime containment is verified; a loopback address alone is not proof (UC-182) | Denied; nothing is sent (UC-183) |
| Local-first / Hybrid | Allowed as above | Allowed as above | Allowed only per dispatch after transfer preview and explicit consent (W4-D1) |

No mode falls back to another connection kind or destination. Redirects and implicit proxies are refused by design; certificate validation, destination and resolved-address checks happen at actual connection (F05). Consent binds destination, model, manifest identity, project and a short expiry; any change requires new consent. A dispatch rechecks privacy mode, grants and consent immediately before sending. Revocation stops future transfers; already sent bytes cannot be recalled and the UI says so. Secrets live in the OS-backed store, never in prompts, manuscripts, logs or diagnostics. Connection tests send dummy content only. Activity records keep metadata (time, model, destination, sizes, outcome), never content.

## 6. Streaming, cancellation and resources (F06)
Stream into a draft buffer outside the manuscript with F06 screening bounds (64 events, 16 KiB per event, 1 MiB queued, 4 MiB decoded per response; connect 10 s, idle 30 s, total 300 s for mock text tests), and never beyond what a Core proposal can hold (`HISTORY_BYTES` 8 MiB for before plus after). Overflow ends the stream as "too large", keeps what arrived as an incomplete draft, and never truncates silently. UI repaint is coalesced; typing is never blocked. Stop has three visible states: stop requested, stopped locally, remote stop unconfirmed. Late events after stop or terminal status are ignored. Switching chapter or project leaves the draft attached to its original base; it is never applied elsewhere. One heavy local inference job at a time; bounded queue; resource reservation released only when the worker actually exits. Failures leave the editor fully usable and offer manual writing (UC-181). No automatic retry: a retry is a new request with fresh checks, and a remote retry asks for consent again with the previous preview pre-filled.

## 7. Proposal creation, review and apply (AA05, AA06, W1)
1. **Create** at terminal status (completed, or partial if the author chooses): Core `Proposal::new` with chapter, base revision, selection range, draft text and the **complete lineage**: every library source whose content entered the context, cited or not. Empty lineage only when the context held manuscript text alone. Core then requires Read, Analyze and Extract for every source; if any is missing, no proposal is created and the author sees which source and grant blocked it.
2. **Review**: side-by-side original and proposal (Core `preview` rechecks revision and rights), the context manifest, model and destination, and an "incomplete" label for partial drafts. The author may edit the proposal text; an edited proposal is a new proposal at the same base with the same lineage.
3. **Accept** is an explicit author action in trusted UI. Core `accept` rechecks base revision, rights and the registry-wide rights revision, then applies one in-memory edit. The UI shows "Accepted, saving…" until W1 durable acknowledgement, then "Saved". If the durable save fails or is uncertain, W1 §4 applies: keep the buffer, never call accept again on the terminal proposal, never create a second revision automatically.
4. **Stale**: a base revision conflict or rights change (including any unrelated grant change, because Core invalidates registry-wide, AA06) blocks apply. Offer: regenerate against the current revision, or open the proposal text beside the manuscript for manual merge. No automatic rebase or revival (UC-188, UC-203, UC-010).
5. **Reject** closes the proposal; payloads are released (not secure erasure).
6. **Sidebar answers** that are not manuscript proposals need Read and Analyze for their sources. "Insert into manuscript" from a sidebar answer creates a proposal with that answer's lineage, so Core's Extract rule applies (W4-D3). Copying text by hand cannot be prevented; the answer shows its sources and whether any lacked Extract.
7. **Canon and learning**: proposals never change Story Bible or canon (W5 separate approval, UC-212); accepted or rejected proposals are not training data.

Scope limit (W4-D2): one contiguous range in one chapter per request. Larger rewrites use a larger selection. Multi-chapter or multi-range atomic edits wait for transactional storage (RC1 P13).

## 8. UI behavior (refines UI04/UI05; Impeccable, writing-first)
```
┌ Chương 3 (rev 41) ───────────────────────┐ ┌ AI ─────────────────────────────┐
│ …đoạn văn đang chọn được tô sáng…         │ │ Task: Rewrite faster pace       │
│                                           │ │ Model: <qualified local model>  │
│                                           │ │ Runs on: this computer · Local-only
│                                           │ │ Context: selection + 2 sources  │
│                                           │ │  (1 not sent: no permission)    │
│                                           │ │ [Run]  [Cancel]                 │
└───────────────────────────────────────────┘ └─────────────────────────────────┘
Proposal for rev 41 · complete
 Original | Proposed            [Accept] [Edit] [Reject]
 Status after accept: Accepted, saving… → Saved
```
States: no model configured, unavailable, out of memory, auth failure, rate limited, timeout, egress blocked by Local-only, consent needed, streaming, stop requested, remote stop unconfirmed, incomplete draft, too large, stale (revision or rights), accepted and saving, save failed. Keyboard reachable, vi/en labels, Vietnamese IME never interrupted by streaming, critical privacy state always visible (UI12).

## 9. Security and injection
Manuscript, library and model output are untrusted data. There are no tools, file access or network actions available to the model in v0.1, so injected text cannot cause effects beyond producing text the author reviews (UC-185, UC-052, UC-011). Model output is never parsed as commands, settings or rights. Imported or generated text cannot grant itself permission (P05 §6). Diagnostics and support reports exclude content and secrets (UC-196 belongs to W6/UI11).

## 10. Acceptance matrix (14 proposed subcases, all NOT RUN)
Labels are planning aids, not additions to the 218 UC catalog. Each future test pins mock providers, synthetic manuscripts and sources with rights records, network monitoring, expected manifests and results. For every denied case assert absence of side effects (no bytes sent, no manuscript change) as well as the message.
| ID | Official requirement / alias | Future observation |
|---|---|---|
| W4-A01 | F05-01 | Mock local and remote providers: correct model, connection kind and capability flags; unsupported capability disabled |
| W4-A02 | F05-02; UG05 / UC-183 | Remote without consent, or consent for a different destination/manifest: zero bytes sent |
| W4-A03 | F05-02; UG04 / UC-182 | Local-only with compatible local API and unverified containment: request blocked with explanation |
| W4-A04 | F05-02 | Redirect, proxy, DNS rebinding, certificate failure: connection refused, no fallback, no secret in logs |
| W4-A05 | F05-03; UG03 / UC-181; F09-03 | No model, OOM, auth failure: editor usable, no fallback, buffer intact |
| W4-A06 | F06-01 | Slow, stalled, malformed, split UTF-8 and oversized streams: bounded memory, explicit terminal status, no silent truncation |
| W4-A07 | F06-02 | Stop during stream and project switch: three stop states shown; late events ignored; no application after stop |
| W4-A08 | F06-03 | Queue saturation: backpressure visible, typing latency within proposed target, no dropped draft text |
| W4-A09 | V02; UG10 / UC-188; UC-010 | Proposal generated at rev N, manuscript now N+1: accept blocked; regenerate or manual merge offered |
| W4-A10 | LD10 / UC-203; AA06 | Grant revoked or any grant changed after proposal: accept blocked as stale; no revival |
| W4-A11 | AA05; Core C06 | Context source lacking Extract: no proposal created; lineage complete in every created proposal; empty only for manuscript-only context |
| W4-A12 | V03; UG07 / UC-185; UC-052 | Injected instructions in manuscript, library source and model output: no effect beyond reviewable text |
| W4-A13 | W1 §4; AA05 | Accept then durable save failure or unknown outcome: no "Saved", no second accept or duplicate revision, reconcile per W1 |
| W4-A14 | FD-T05 / UC-212; UI04 | Output suggesting a canon or rule change together with a manuscript edit: only the manuscript proposal is offered; canon goes to W5 approval |

F05-01..03, F06-01..03 and F09 remain the official tests; V02/V03 and F13 are not replaced. Mock providers and fixtures do not exist yet.

## 11. Candidates and execution gate
No dependency, provider, model or runtime is chosen. Official research candidates remain reqwest/Tokio for transport and streaming and Candle for native inference (G0 preflight); no API claim is made here, so Context7 was not consulted for this design. Before any API, version, configuration or command claim: Context7 plus exact upstream release inspection and A01–A07. Native local inference needs F09 hardware evidence; compatible local API needs a verified runtime trust boundary; remote API needs consent flows and third-party cost disclosure. Tests use mock providers and synthetic data in a Windows 11 x64 VM with monitored egress. Nothing runs now.

## 12. Choices made and open items
Claude's calls (owner can override in one word): the approaches in §3; W4-C1 per-source destination permission separate from Core `Export`; W4-D1 per-dispatch remote consent in v0.1; W4-D2 one contiguous range per request; W4-D3 sidebar insertion goes through a proposal so Extract applies; partial drafts may be accepted but are labeled incomplete.

**Owner decision, later (not needed for this design):** which connection kind to qualify first. Native local inference keeps data on the machine but needs hardware and F08/F09 work; a compatible local API is cheaper to try but cannot be Local-only until its containment is proven; a remote API is quickest to qualify but sends text out and may cost the user money. This changes cost and hardware, so it is the owner's call when implementation is authorized.

Findings recorded, not decided:
- **W4-F1** Core invalidates every source-backed pending proposal on any grant change (AA06). Safe but may surprise authors; the UI must explain "rights changed".
- **W4-F2** Core accept is an in-memory transition with no durable decision record (AA05); W1 integration must make edit, revision and decision consistent before "Saved".
- **W4-F3** Core caps a proposal at 8 MiB for before plus after; very large selections must be refused early with a clear message.
- **W4-F4** Core has no destination or expiry for grants (RC1 P18); W3 validity records and W4-C1 carry them at the library layer, which needs review against Core semantics before implementation.

B2's 20 findings stay OPEN; W4 relies on AA05/AA06/AA07 as written and closes none.

## 13. Handoff
W4 v0.1 is a local design candidate. B3 write HOLD: not synced to GitHub; Cognee receives only a short non-sensitive status note. Next design-only package per B4 is W5 (basic Story Bible), which needs W1/W3 and uses W4 only for AI suggestions. Core RC1 FROZEN, Q1 LOCKED / NOT RUN / NO PASS, F05/F06/F09 NOT RUN, F13 BLOCKED, 218 UC NOT RUN. No build, install, download, model call, dispatch, Core or `main` change, or paid work.

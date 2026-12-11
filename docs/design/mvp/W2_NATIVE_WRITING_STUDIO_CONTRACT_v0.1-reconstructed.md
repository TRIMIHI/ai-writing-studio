# AI Writing Studio — W2 Native Writing Studio Contract v0.1 (reconstructed)

> **RECONSTRUCTION, NOT THE ORIGINAL.** The original `AWS_W2_NATIVE_WRITING_STUDIO_CONTRACT_v0.1.md` (written in the ChatGPT track; its SHA-256 was never recorded, see `docs/product/B3_DESIGN_BASELINE_INDEX.md`) was lost by 2026-12-11. Claude rebuilt this file on 2026-12-11 from what the repository still holds. If the original turns up, the original wins and this file is replaced.
>
> **How to read the tags.** `[src: …]` means the statement is taken from a named file and section in this repository. `[INFERRED]` means Claude wrote it to fill a gap. Much less is known about W2 than about W1: W3, W4 and W7 say they did not read W2, and no other file cites a W2 section or subcase. So the structure, the subcase IDs and most wording here are `[INFERRED]`; the requirements behind them come from UI02–UI04, UI12, F01–F03, V01 and V09.

> **Tóm tắt cho chủ dự án (tiếng Việt).** Bản gốc W2 do ChatGPT viết đã bị mất, và các tài liệu khác hầu như không trích W2, nên bản dựng lại này chủ yếu dựa trên thiết kế giao diện UI02–UI04 đã duyệt và các tiêu chuẩn kiểm thử F01–F03. W2 là phần "ứng dụng thật" mà anh nhìn thấy: mở máy không cần mạng, tạo hoặc mở dự án, danh sách chương bên trái, ô soạn thảo ở giữa gõ được tiếng Việt bằng Unikey, EVKey, OpenKey hay bộ gõ của Windows, có hoàn tác, tìm và thay, tự lưu qua W1, dùng được hoàn toàn bằng bàn phím, có tiếng Việt và tiếng Anh. Phần lớn nội dung được đánh dấu `[INFERRED]` (Claude suy ra), anh nên xem lại trước khi dùng làm cổng triển khai.

## 1. Scope and authorities
W2 is the B4 work package for the native studio the author sees in the MVP: app shell, first run, project home, and the writing workspace with a basic text editor and chapter manager. It sits between Core/W1 (data) and W3–W6 (features that appear in the right panel or menus). [INFERRED: role; the parts are from SPECIFICATION Delivery "project create/open/save, basic editor/chapter manager … Vietnamese/English" and UI02–UI04.]

Authorities: SPECIFICATION v0.2 (UI, Delivery, benchmarks), ARCHITECTURE v0.1 §2 ("UI invokes application commands, never direct database or provider calls"), §6, §8, FEASIBILITY §1, TECHNICAL_TEST_STANDARDS F01–F03, TECHNICAL_VALIDATION_PLAN V01 and V09, UI01–UI04, UI11, UI12, `docs/gates/f01-ui-dependency/G1_F01_R02_CONTROLLED_NATIVE_BOUNDARY.md`. [src: those files]

Known open points carried from the ChatGPT track: actual Vietnamese IME and graphemes, and bounded history/search, remain unverified. [src: HANDOFF_CHATGPT_2026-12-10 "W2 actual Vietnamese IME/graphemes and bounded history/search remain unverified"]

## 2. Goals, non-goals, anti-goals
- **Goals.** Open a chapter and type immediately, without AI or network. Exact text in, exact text out, including Vietnamese composed by any common IME. Every critical control reachable by keyboard and labeled for a screen reader. Never block the UI on IO, indexing or AI. [src: UI04 Audience; F01-02 pass line; F02 pass line; ARCHITECTURE §6]
- **Non-goals (v0.1).** Rich text and a visual/Markdown dual view, scenes, branches, multiple open chapters or docking, templates beyond blank, the `.awsp` package. [src: UI04 "MVP basic editor … advanced rich text, scenes, branches … later", "One active chapter initially, no complex docking"; UI03 MVP list]
- **Anti-goals.** WebView or any non-Rust application code. Shortcuts or autosave interrupting IME composition. A "Saved" label before W1 acknowledges. Silently discarding formatting or text. Reading private manuscript content for previews. [src: SPECIFICATION Product; UI04 Accessibility; UI04 States; UI04 Editor; UI03 Home]

## 3. Approaches considered
| Question | Options | Choice |
|---|---|---|
| UI toolkit | egui/eframe; Iced; Slint; native Win32 | **egui/eframe is the primary research candidate, not a selection.** Iced only if upstream screen-reader support lands (iced-rs/iced#552); Slint deprioritised (separate markup); a native Win32 editor control is an editor-only reserve. [src: ARCHITECTURE §8 owner decision 2026-12-10; FEASIBILITY §1] |
| Editor widget | toolkit text widget vs. custom editor | Decide only after F03-01 measures the candidate widget's whole-buffer per-frame layout cost on a 50k-word chapter. [src: TECHNICAL_TEST_STANDARDS F03-01 note 2026-12-10] |
| Document model in MVP | plain text/Markdown source vs. shared rich model | **Plain text/Markdown source**; the shared model comes later after feasibility, with loss warnings. [src: UI04 Editor; ARCHITECTURE §8 "Basic editor first"] |
| Where edits live | editor owns text vs. W1 owns text | **W1 owns durable text; the editor holds a buffer** and saves through application commands. [src: ARCHITECTURE §2 and §4 Edit] [INFERRED: phrasing] |

## 4. Shell and first run (V01)
- Native window, no WebView; launches and navigates offline; a missing GPU or rendering backend degrades or reports clearly, it does not crash silently. [src: F01-01, F01-03]
- First run: welcome, language and theme, storage location, optional AI setup (skippable, "later" allowed), start writing. No account, telemetry or mandatory download. Default privacy Local-only. Interrupted onboarding resumes without replaying side effects. [src: UI03 First run]
- Home: continue last project, create, open, recover; recent list with name, location, last opened, verified save/recovery state; missing path offers locate or remove-from-recent, never delete. [src: UI03 Home]
- Create: name and destination required; validates Windows reserved names, collisions, free space and permissions; never overwrites; opens Writing with an empty first chapter. Staging and commit go through W1. [src: UI03 Create] [INFERRED: "through W1"]

## 5. Writing workspace
- Layout per UI02/UI04: left chapter tree, central editor, optional right tabs (AI, Story Bible, Notes, Reference — each filled by its own W package), minimal toolbar with chapter title, word count, save/privacy/model status. F11 focus mode keeps critical alerts. [src: UI04 Layout; UI11 "Critical alerts survive focus mode"]
- Chapters: create, rename, reorder (drag with a keyboard alternative), delete with explicit confirmation and recovery where supported. Chapter IDs are W1 persistent IDs, so renaming or reordering never changes identity. [src: UI04 Editor and organization "Stable document IDs; drag reorder has keyboard alternative"] [INFERRED: link to W1 IDs]
- Editor: Unicode text, undo/redo, selection, find and replace with a preview before bulk replace, configurable font, line spacing and measure. Word count is language-aware or labeled approximate. [src: UI04 Editor]
- Bounded history and search: undo history and search results have explicit limits so a million-word project cannot exhaust memory or freeze the UI; limits are reported, not hit silently. [src: HANDOFF_CHATGPT open point; SPECIFICATION "bounded task queues, responsive UI"; F03-03 memory pressure] [INFERRED: the rule itself]
- Large documents: bounded rendering, background indexing, stable IDs while streaming or searching. [src: UI04; F03-01/02]

## 6. Text input and Vietnamese IME (F02)
- Exact text: scripted edit sequences with Unicode graphemes and undo/redo end with the exact expected text; undo restores the original. [src: F02-01]
- TSF IMEs (Microsoft Vietnamese Telex and Number-key): preedit, commit and cancel behave correctly. [src: F02-02a]
- Keyboard-hook IMEs (UniKey, EVKey, OpenKey) that erase with synthesised Backspace and inject Unicode via SendInput: no dropped or duplicated characters, including fast typing with several Backspaces in one frame. [src: F02-02b]
- Autosave, shortcuts and focus changes never interrupt an active composition; a save that falls during composition waits until it commits or cancels. [src: UI04 Accessibility "Vietnamese IME composition not interrupted by shortcuts/autosave"] [INFERRED: "waits until it commits or cancels"]
- Pasting or opening unsupported formatting warns before any conversion. [src: F02-03; UI04]

## 7. Saving and states (uses W1)
- Autosave is debounced (proposed ≤5 s, not measured) and goes through W1; the status shows dirty, saving, saved, save failed, outcome unknown, read-only, conflict exactly as W1 reports them. [src: UI04 States; W1 §5.1 reconstructed]
- Switching chapter or project flushes pending edits; if the flush fails the switch is blocked with recovery options (stay, retry, save a safe copy). [src: UI04 States; UI03 Open/import]
- Other states shown: empty chapter prompt (disappears on typing), loading (non-blocking), locked, offline or model unavailable, disk full, missing reference. [src: UI04 States; UI03 UX]
- No manuscript text or secrets in logs. [src: UI04 States]

## 8. Accessibility and language (V09, F01-02)
Keyboard navigation and visible focus everywhere; accessible editor and selection for Narrator; 100/150/200% DPI and a narrow 1024×768 layout without critical clipping; normal text contrast ≥4.5:1, large text and non-text ≥3:1; reduced motion; all labels from Vietnamese/English locale keys. [src: F01-02 pass line; UI04 Accessibility; UI12]

## 9. Acceptance matrix (14 proposed subcases, all NOT RUN)
All IDs and wording below are `[INFERRED]` (no source cites a W2 subcase).

| ID | Trace | Observation |
|---|---|---|
| W2-A01 | F01-01; V01; UG01 | First launch offline, skip AI, reach an editable empty chapter |
| W2-A02 | UI03 Create | Create with reserved name, collision, no space or no permission: refused with an actionable message, nothing overwritten |
| W2-A03 | UI03 Home | Missing recent path: locate or remove from recent; no file deleted |
| W2-A04 | UI04; W1-A01 | Chapter create, rename, reorder by keyboard and by drag: IDs unchanged after reopen |
| W2-A05 | F02-01 | 100 scripted edit sequences with graphemes, undo/redo: exact text |
| W2-A06 | F02-02a | Microsoft Vietnamese Telex and Number-key: preedit, commit, cancel exact |
| W2-A07 | F02-02b | UniKey/EVKey/OpenKey fast typing with several Backspaces per frame: nothing dropped or duplicated |
| W2-A08 | UI04; F02-02 | Autosave and shortcuts during composition do not break it |
| W2-A09 | UI04 | Find/replace shows a preview before bulk replace; one undo reverts it |
| W2-A10 | W1-A03/A04 | Status never shows "Saved" before W1 acknowledges; failure keeps the buffer and offers retry or safe copy |
| W2-A11 | UI04; UI03 | Chapter or project switch with a failing save is blocked with recovery options |
| W2-A12 | F03-01/03 | 50k-word chapter and 1M-word synthetic project: UI stays responsive, history and search stay within their bounds, limits reported |
| W2-A13 | F01-02; V09 | Keyboard-only and Narrator through create, type, save, reopen; focus visible; vi/en labels |
| W2-A14 | F01-02 | 100/150/200% DPI and 1024×768: no critical clipping; contrast thresholds met |

**Runner limits.** W2-A06, A07, A08, A13 and A14 need a real Windows 11 desktop with the IMEs and Narrator; the free Windows Server runner cannot prove them. The project has no Windows 11 reference machine, so these stay BLOCKED until one is available. W2-A05 and the logic parts of A09–A12 can run as unit or integration tests. [src: W7 "no Windows 11 reference machine"; CLOUD_FIRST_TESTING_PLAN G7 "Full desktop end-to-end accessibility … qualification" outside cloud] [INFERRED: the split per subcase]

## 10. Choices and open items
- **W2-F1** The original W2 is lost and was barely cited; nearly all of this file is `[INFERRED]` and needs the owner's review before W2 becomes an implementation gate.
- **W2-F2** Toolkit and editor widget are not chosen; they wait on F01–F03 evidence and F13 review.
- **W2-F3** Concrete bounds for undo history and search results are not set; they come from F03 measurements.
- **W2-F4** IME and accessibility evidence needs a Windows 11 desktop (see runner limits).

## 11. Handoff
Reconstructed design candidate, NOT RUN, no code, no dependency chosen. Core RC1 frozen; `main` untouched; Q1 not unlocked. Work plan: `docs/superpowers/plans/2026-12-11-w2-native-writing-studio.md`.

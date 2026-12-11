# F01 S01 probe result (G1 v0.2, way A)

Run 48853573426 on a free `windows-2025` runner, 2026-12-11, workflow
`.github/workflows/f01-s01-probe.yml` at main 34852a2, source commit f435399.
Workflow relocked on main at c7403bd.

| Item | Result |
|---|---|
| Toolchain | rustc/cargo 1.100.1, MSVC link 14.52.37025 (same hash as Q3) |
| Fetch (`cargo fetch --locked`) | ok, 14.8 s, about 115 MB received |
| Build (`--offline --locked --release`) | ok, 4 min 7 s, about 1.1 GB disk used |
| Exe | 12,355,584 bytes, sha256 47ad6180...f391 |
| Session | id 2, interactive, one screen 1024x768, Hyper-V video |
| Adapter | Dx12, type Cpu, "Microsoft Basic Render Driver" (WARP) |
| First frame | 989 ms |
| 120 frames | 3,336 ms, exit 0 |
| vctip block | made and removed |

Meaning: the free runner can build candidate A and draw an egui window with
WARP (software DirectX 12). It does not say anything about real GPUs,
Narrator, Vietnamese IMEs or Windows 11; those still need a real machine.

Note: the runner's Cargo.lock hash differs from the Linux one because Git
on Windows checked the file out with CRLF line endings; `--locked` accepted it.

## Lock check (2026-12-11, after the run)

The run above used a lock made on 2026-12-11, in which nine crates were newer
than in the reviewed R02A lock (2026-12-10). Four of them were in the Windows
build set: ahash 0.8.17, moxcms 0.8.2, pxfm 0.2.1, tracing-core 0.1.37.
The lock is now pinned back (commit d6cdd38): with the root package renamed it
is byte-identical to the reviewed lock (sha256 f92723f5...e2f2a6), and the
Windows build set equals the reviewed 148 crates. The F01 window result has
not been repeated with the pinned lock; the four changes are patch-level.

Licences, SBOM and the vulnerability note: see `third-party/LICENCE_REVIEW.md`.

## G1 probes F01–F03, run 48858886196 (2026-12-11, success)

Workflow `.github/workflows/g1-probes.yml` (main 2a015b5, relocked at e436e0d), commit 1ae7431, free `windows-2025` runner, WARP software renderer (no GPU). Reviewed before the push; seven review points fixed.

- Lock: the runner's file hash 24b4c1ff… is the reviewed lock c7054e71… with CRLF line endings (checked locally). Same 148 Windows crates.
- Fetch 5.8 s (about 115 MB), build 3 min 3 s (about 1.1 GB disk). Session 2, interactive, 1024x768.
- **F01 again (pinned lock):** first frame 558 ms, 120 frames, exit 0.
- **F02 typing and undo:** 82 characters typed with real Windows input (Vietnamese with all tone marks, newline, ü é 末 —) arrived exactly. The emoji 😀 did not arrive: winit 0.30.13 handles each half of a UTF-16 surrogate pair alone when it comes from SendInput, so this was expected and kept out of the pass check. Ctrl+Z after a 1.5 s pause removed the whole typed text in one step (final text was only the stop mark).
- **F03 long manuscript:** synthetic 60 chapters × 5,000 words (1.33 M characters) built in 2 ms; chapter ids stable and unique; search for "kiếm" found 15,008 matches by both methods. Chapter of 22,287 characters opened with 21.7 ms layout. 300 of 300 typed characters (plus stop mark) arrived. App work per frame while typing: median 2.5 ms, 95th percentile 3.4 ms. But the screen updated only about every 231 ms (95th percentile 249 ms) while typing at one key per 30 ms; the time goes to drawing on the CPU renderer, not to the app. Working set 67 MB, private memory 286 MB.

Open: the 231 ms screen update gap must be measured on a real Windows 11 machine with a GPU before F03 can count as passed; emoji input must be checked with the Windows emoji panel or an IME on a real machine; undo granularity is a design question for the editor.

## Run 48861773782: F04 system fonts (2026-12-11, success)

Free windows-2025 runner, commit a05f517, same pinned toolchain and lock (CRLF sha 24b4c1ff…). One build with egui's bundled fonts and one with `--no-default-features` (no bundled fonts). Each check covers 146 precomposed Vietnamese letters and 8 combining marks, in proportional and monospace text.

- **Bundled fonts (baseline):** all covered, but only with help from Windows: Ubuntu-Light and Hack lack some Vietnamese letters, and the system fallback filled them with Arial and Consolas.
- **No bundled fonts, system fallback:** all covered, by Arial and Consolas. First frame 12 ms.
- **Segoe UI and Consolas only, fallback off:** both files present on the runner and loaded; all covered. First frame 7 ms.
- Exe size 12.25 MB with bundled fonts, 11.57 MB without.

Open: the check asks the font engine whether each character has a glyph; a person should still look at the rendered text on a real Windows 11 machine. The runner's culture was en-US.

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

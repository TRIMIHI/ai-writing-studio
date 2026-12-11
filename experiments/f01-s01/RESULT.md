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

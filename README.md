# ai-writing-studio
Open-source, local-first, Rust-native AI writing studio for reading, learning, training, storytelling, and publishing.

Windows first, works offline, Vietnamese and English. All application code is Rust. Zero-cost policy: no paid services.

## Status (2026-12-10)
Phase 0: specification, architecture and UI design are approved; there is no runnable application yet.
- Core library C01–C06 (`src/`, Rust standard library only) is frozen as candidate RC1 at `bf0c727`. 54 unit tests are written and have not been run yet.
- Test-runner qualification Q1 passed within its own scope; Q2 is being prepared; core test runs (Q3) and the native UI (C08) are blocked.
- Every step needs the owner's approval. Current state and next steps: [`docs/HANDOFF.md`](docs/HANDOFF.md) (Vietnamese).

## Where to start
| Read | For |
|---|---|
| [`docs/README.md`](docs/README.md) | Index of all documents, folder map, old-to-new path table |
| [`docs/HANDOFF.md`](docs/HANDOFF.md) | Current status, working rules, next steps, step log |
| [`docs/product/SPECIFICATION.md`](docs/product/SPECIFICATION.md), [`docs/product/ARCHITECTURE.md`](docs/product/ARCHITECTURE.md) | What the product is and how it is built |
| [`ROADMAP.md`](ROADMAP.md) | Approved roadmap (first 12 lines), then the core status log |

## Repository layout
| Path | Contents |
|---|---|
| `src/`, `Cargo.toml`, `Cargo.lock` | Core library, frozen as RC1; changes need separate approval |
| `docs/` | Index and handoff files |
| `docs/product/` | Specification, architecture, feasibility, design baseline index |
| `docs/process/` | Development process, zero-cost policy |
| `docs/validation/` | Technical validation plans and test standards |
| `docs/ui/` | UI01–UI12 design |
| `docs/superpowers/` | Work plans and design specs |
| `docs/gates/` | Approval gate records (G0, G1, S00, F01, C07/Q1) |
| `docs/experiments/` | Inert drafts (workflows, scripts) referenced by the gate records |
| `.github/workflows/` | Manual-only workflows; nothing runs on push |

## Branches
| Branch | Contents |
|---|---|
| `main` | Documents and the locked Q1 workflow; not yet reorganized |
| `dev/core-c01` | Core source and all current documents (this layout) |
| `experiment/s00-smoke` | S00 Rust smoke test |

## Tiếng Việt
Ứng dụng máy tính mã nguồn mở để đọc, học, huấn luyện mô hình, viết truyện, kiểm tra chất lượng và xuất bản; viết bằng Rust, ưu tiên Windows, chạy cục bộ. Bắt đầu đọc từ [`docs/HANDOFF.md`](docs/HANDOFF.md) (trạng thái hiện tại) và [`docs/README.md`](docs/README.md) (mục lục tài liệu).

## License
AI Writing Studio is free software, licensed under the GNU General Public License, version 3 or (at your option) any later version (`GPL-3.0-or-later`). The full text is in [`LICENSE`](LICENSE).

Bundled third-party code and fonts keep their own licences. Their texts ship with any release, as listed for each experiment (for example [`experiments/f01-s01/third-party/`](https://github.com/TRIMIHI/ai-writing-studio/tree/experiment/f01-s01/experiments/f01-s01/third-party) on the `experiment/f01-s01` branch).

Giấy phép: GPL-3.0 hoặc mới hơn (xem [`LICENSE`](LICENSE)). Thư viện và phông chữ đi kèm giữ giấy phép riêng của chúng.

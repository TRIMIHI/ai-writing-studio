# Feasibility — research round 1 (2026-12-09)
Status: desk research only; no code or benchmarks. Candidates, not selections.
- F01–F03: compare egui/eframe and Iced on Windows; basic text widgets exist, rich editing, Vietnamese IME, grapheme correctness, accessibility and long manuscript performance remain unverified. Slint remains candidate subject to Rust-only UI source constraint. Sources: https://github.com/emilk/egui ; https://docs.rs/egui_richedit/latest/egui_richedit/ ; https://github.com/iced-rs/iced
- F04: redb documents pure Rust ACID/MVCC/crash safety; test actual project transactions, original files and recovery. https://docs.rs/redb/latest/redb/
- F05–F07: evaluate provider HTTP streaming/cancellation, local-only network policy and retrieval; no runtime selected.
- F08–F09: Candle supports CPU/GPU inference and quantized models; Burn supports training/autodiff and multiple backends. Neither establishes target-model QLoRA on Windows. Burn documents no quantization-aware training; this is not proof of QLoRA incompatibility. Test supported model, adapter gradients, checkpoint/reload, evaluation and actual device support. https://github.com/huggingface/candle ; https://burn.dev/docs/burn/
- F10–F12: document formats, OCR and extension sandbox require further research and tests.
- F13: Apache-2.0 code may be incorporated into GPLv3 works, not generally the reverse; component boundaries, distribution and dependencies need audit. https://www.apache.org/licenses/GPL-compatibility . No license chosen.
- F14: packaging/signing/update rollback require further research.
## Proposed validation order
First UI/IME/long editor, storage recovery, AI streaming/privacy; then training/GPU, format fidelity, sandbox and packaging. Define Windows reference machines, dependency inventory, reproducible pass/fail criteria before testing. Separate approval required for disposable Rust PoCs; no application implementation.

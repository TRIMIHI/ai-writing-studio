//! W1 durable project store (work package W1, F04).
//!
//! Design: `docs/design/mvp/W1_DURABLE_PROJECT_CONTRACT_v0.1-reconstructed.md`.
//! Plan: `docs/superpowers/plans/2026-12-11-w1-durable-project.md`.
//! Core RC1 is called, never edited. Standard library only, except the on-disk
//! backend in `disk`, which uses redb (vendored in `vendor/`).
pub mod id;
pub(crate) mod codec;
pub mod sha256;
pub mod store;
pub mod save;
pub mod disk;
pub mod stage;
pub mod backup;
#[cfg(test)]
pub(crate) mod fake;

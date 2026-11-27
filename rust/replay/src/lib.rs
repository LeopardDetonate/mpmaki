// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! IAP replay crate: deterministic event-time replay driving order books,
//! with snapshot emission and checkpoint/restart (API_CORE.md §5).

pub mod engine;

pub use engine::{EngineCheckpoint, ReplayEngine, ReplaySummary, Universe, ENGINE_CHECKPOINT_VERSION};

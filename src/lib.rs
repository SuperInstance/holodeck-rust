//! Holodeck Rust v0.3 — Advanced FLUX-LCAR MUD Library
//!
//! Pure Rust implementation with:
//! - Room graph with gauges, exits, data sources (REAL/SIM)
//! - Scoped communication (say/tell/yell/gossip/note/mail)
//! - Combat engine with evolving scripts
//! - Living manuals that improve across generations
//! - Permission levels (Greenhorn → Architect)

pub mod agent;
pub mod combat;
pub mod comms;
pub mod director;
pub mod evolution;
pub mod games;
pub mod gauge;
pub mod holodeck;
pub mod manual;
pub mod npc;
pub mod npc_refresh;
pub mod permission;
pub mod room;
pub mod sonar_vision;

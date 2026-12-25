//! opencode-core: the on-device agent harness.
//!
//! Pure Rust, no HTTP listener, no WebSocket, no `opencode pair`.
//! Model inference goes through `opencode-ai` with its default features,
//! which deliberately exclude the `websocket` and `full` feature bundles.

pub mod session;
pub mod sessions;
pub mod snapshot;
pub mod space;
pub mod store;
pub mod agent;
pub mod artifact;
pub mod automation;
pub mod chat;
pub mod compaction;
pub mod config;
pub mod form;
pub mod lsp;
pub mod mcp;
pub mod model;
pub mod plugins;
pub mod project;
pub mod vcs;
pub mod worktree;
pub mod permission_prompt;
pub mod permissions;
pub mod tools;
pub mod terminal;
pub mod agent_loop;
pub mod dispatch;

pub use session::Session;
pub use store::Store;

/// Re-export the AI client so callers don't depend on opencode-ai directly.
pub use opencode_ai::Client as AiClient;
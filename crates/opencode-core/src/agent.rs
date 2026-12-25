use crate::session::Session;

/// Minimal agent engine placeholder.
/// Full V2 parity (tools, permissions, compaction, MCP, LSP, ...) is staged later.
pub struct Agent {
    pub session: Session,
}

impl Agent {
    pub fn new(session: Session) -> Self {
        Self { session }
    }

    pub fn system_prompt(&self) -> &'static str {
        "You are OpenCode, a coding agent running on-device (Android). \
         No network server, no WebSocket, no pairing. \
         Use tools carefully and ask before destructive actions."
    }
}
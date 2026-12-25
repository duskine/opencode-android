#[derive(Debug, Clone)]
pub struct LspServer { pub language: String, pub command: String }

pub struct LspRegistry { servers: Vec<LspServer> }
impl LspRegistry {
    pub fn new() -> Self { Self { servers: vec![] } }
    pub fn add(&mut self, s: LspServer) { self.servers.push(s); }
    pub fn list(&self) -> &[LspServer] { &self.servers }
}
impl Default for LspRegistry { fn default() -> Self { Self::new() } }
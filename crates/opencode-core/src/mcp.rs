#[derive(Debug, Clone)]
pub struct McpServer { pub name: String, pub url: String }

pub struct McpRegistry { servers: Vec<McpServer> }
impl McpRegistry {
    pub fn new() -> Self { Self { servers: vec![] } }
    pub fn add(&mut self, s: McpServer) { self.servers.push(s); }
    pub fn list(&self) -> &[McpServer] { &self.servers }
}
impl Default for McpRegistry { fn default() -> Self { Self::new() } }
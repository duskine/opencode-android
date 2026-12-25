#[derive(Debug, Clone)]
pub struct Worktree { pub name: String, pub directory: String }

pub struct WorktreeManager { items: Vec<Worktree> }
impl WorktreeManager {
    pub fn new() -> Self { Self { items: vec![] } }
    pub fn create(&mut self, name: &str, directory: &str) { self.items.push(Worktree { name: name.to_string(), directory: directory.to_string() }); }
    pub fn list(&self) -> &[Worktree] { &self.items }
    pub fn remove(&mut self, name: &str) { self.items.retain(|w| w.name != name); }
}
impl Default for WorktreeManager { fn default() -> Self { Self::new() } }
#[derive(Debug, Clone)]
pub struct Artifact { pub id: String, pub name: String, pub visibility: String }

pub struct ArtifactStore { items: Vec<Artifact> }
impl ArtifactStore {
    pub fn new() -> Self { Self { items: vec![] } }
    pub fn add(&mut self, a: Artifact) { self.items.push(a); }
    pub fn list(&self) -> &[Artifact] { &self.items }
}
impl Default for ArtifactStore { fn default() -> Self { Self::new() } }
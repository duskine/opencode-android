#[derive(Debug, Clone)]
pub struct Snapshot { pub id: String, pub label: String }

pub struct SnapshotStore { snaps: Vec<Snapshot> }
impl SnapshotStore {
    pub fn new() -> Self { Self { snaps: vec![] } }
    pub fn add(&mut self, s: Snapshot) { self.snaps.push(s); }
    pub fn list(&self) -> &[Snapshot] { &self.snaps }
}
impl Default for SnapshotStore { fn default() -> Self { Self::new() } }
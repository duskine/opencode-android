#[derive(Debug, Clone)]
pub struct SpaceEntry { pub key: String, pub value: String }

pub struct Space { entries: Vec<SpaceEntry> }
impl Space {
    pub fn new() -> Self { Self { entries: vec![] } }
    pub fn set(&mut self, key: &str, value: &str) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.key == key) { e.value = value.to_string(); }
        else { self.entries.push(SpaceEntry { key: key.to_string(), value: value.to_string() }); }
    }
    pub fn get(&self, key: &str) -> Option<&str> { self.entries.iter().find(|e| e.key == key).map(|e| e.value.as_str()) }
}
impl Default for Space { fn default() -> Self { Self::new() } }
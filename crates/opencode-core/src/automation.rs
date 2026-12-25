#[derive(Debug, Clone)]
pub struct Automation { pub id: String, pub cron: String, pub prompt: String, pub enabled: bool }

pub struct AutomationRegistry { items: Vec<Automation> }
impl AutomationRegistry {
    pub fn new() -> Self { Self { items: vec![] } }
    pub fn add(&mut self, a: Automation) { self.items.push(a); }
    pub fn list(&self) -> &[Automation] { &self.items }
    pub fn toggle(&mut self, id: &str, enabled: bool) {
        if let Some(a) = self.items.iter_mut().find(|a| a.id == id) { a.enabled = enabled; }
    }
}
impl Default for AutomationRegistry { fn default() -> Self { Self::new() } }
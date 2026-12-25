use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub prompt: String,
}

pub trait Plugin: Send + Sync {
    fn id(&self) -> &'static str;
    fn on_load(&self) {}
}

pub struct PluginRegistry {
    plugins: Vec<Box<dyn Plugin>>,
    skills: Vec<Skill>,
}

impl PluginRegistry {
    pub fn new() -> Self { Self { plugins: vec![], skills: vec![] } }
    pub fn register(&mut self, p: Box<dyn Plugin>) { self.plugins.push(p); }
    pub fn add_skill(&mut self, s: Skill) { self.skills.push(s); }
    pub fn skills(&self) -> &[Skill] { &self.skills }
    pub fn plugin_ids(&self) -> Vec<&'static str> { self.plugins.iter().map(|p| p.id()).collect() }
}

impl Default for PluginRegistry {
    fn default() -> Self { Self::new() }
}
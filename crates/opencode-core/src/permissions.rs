use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect { Allow, Deny, Ask }

pub struct Ruleset {
    rules: HashMap<String, Effect>,
    default: Effect,
}

impl Ruleset {
    pub fn new(default: Effect) -> Self { Self { rules: HashMap::new(), default } }
    pub fn set(&mut self, tool: impl Into<String>, e: Effect) { self.rules.insert(tool.into(), e); }
    pub fn effect_for(&self, tool: &str) -> Effect { *self.rules.get(tool).unwrap_or(&self.default) }
}

impl Default for Ruleset {
    fn default() -> Self { Self::new(Effect::Ask) }
}
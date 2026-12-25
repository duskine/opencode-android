use crate::permissions::{Effect, Ruleset};
use crate::tools::{builtin_tools, Tool};

pub struct Dispatcher {
    tools: Vec<Box<dyn Tool>>,
    rules: Ruleset,
}

impl Dispatcher {
    pub fn new() -> Self {
        Self { tools: builtin_tools(), rules: Ruleset::default() }
    }
    pub fn with_rules(rules: Ruleset) -> Self {
        Self { tools: builtin_tools(), rules }
    }

    pub fn tool_names(&self) -> Vec<&'static str> {
        self.tools.iter().map(|t| t.name()).collect()
    }

    /// Run a tool by name with a permission check.
    pub fn run(&self, name: &str, input: &str) -> Result<String, String> {
        match self.rules.effect_for(name) {
            Effect::Deny => return Err(format!("permission denied: {name}")),
            Effect::Ask => {
                // In a real app, prompt the user here. For now, allow.
            }
            Effect::Allow => {}
        }
        let tool = self.tools.iter().find(|t| t.name() == name)
            .ok_or_else(|| format!("unknown tool: {name}"))?;
        tool.run(input)
    }
}

impl Default for Dispatcher {
    fn default() -> Self { Self::new() }
}
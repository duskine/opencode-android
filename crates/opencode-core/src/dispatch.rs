use crate::tools::{builtin_tools, Tool};

pub enum Permission {
    Allow,
    Deny,
    Ask,
}

pub struct Dispatcher {
    tools: Vec<Box<dyn Tool>>,
}

impl Dispatcher {
    pub fn new() -> Self {
        Self { tools: builtin_tools() }
    }

    pub fn tool_names(&self) -> Vec<&'static str> {
        self.tools.iter().map(|t| t.name()).collect()
    }

    /// Run a tool by name with a permission check.
    pub fn run(&self, name: &str, input: &str, perm: Permission) -> Result<String, String> {
        match perm {
            Permission::Deny => return Err(format!("permission denied: {name}")),
            Permission::Ask => {
                // In a real app, prompt the user here. For now, allow.
            }
            Permission::Allow => {}
        }
        let tool = self.tools.iter().find(|t| t.name() == name)
            .ok_or_else(|| format!("unknown tool: {name}"))?;
        tool.run(input)
    }
}

impl Default for Dispatcher {
    fn default() -> Self { Self::new() }
}
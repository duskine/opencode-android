use crate::permissions::Effect;

/// Trait for prompting the user for permission (implemented by UI layer).
pub trait PermissionPrompter: Send + Sync {
    fn ask(&self, tool: &str, input: &str) -> Effect;
}

/// A prompter that always allows (default for headless/tests).
pub struct AllowAll;
impl PermissionPrompter for AllowAll {
    fn ask(&self, _tool: &str, _input: &str) -> Effect { Effect::Allow }
}
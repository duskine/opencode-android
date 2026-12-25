#[derive(Debug, Clone)]
pub struct Project { pub id: String, pub directory: String, pub vcs: Option<String> }

pub struct ProjectRegistry { projects: Vec<Project> }
impl ProjectRegistry {
    pub fn new() -> Self { Self { projects: vec![] } }
    pub fn add(&mut self, p: Project) { self.projects.push(p); }
    pub fn list(&self) -> &[Project] { &self.projects }
    pub fn find(&self, id: &str) -> Option<&Project> { self.projects.iter().find(|p| p.id == id) }
}
impl Default for ProjectRegistry { fn default() -> Self { Self::new() } }
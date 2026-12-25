use std::path::Path;
use std::process::Command;

pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn run(&self, input: &str) -> Result<String, String>;
}

pub struct ReadFile;
impl Tool for ReadFile {
    fn name(&self) -> &'static str { "read_file" }
    fn description(&self) -> &'static str { "Read a UTF-8 file by path." }
    fn run(&self, input: &str) -> Result<String, String> {
        std::fs::read_to_string(input.trim()).map_err(|e| e.to_string())
    }
}

pub struct ListDir;
impl Tool for ListDir {
    fn name(&self) -> &'static str { "list_dir" }
    fn description(&self) -> &'static str { "List entries in a directory." }
    fn run(&self, input: &str) -> Result<String, String> {
        let mut out = String::new();
        for e in std::fs::read_dir(input.trim()).map_err(|e| e.to_string())? {
            let e = e.map_err(|e| e.to_string())?;
            out.push_str(&format!("{}\n", e.path().display()));
        }
        Ok(out)
    }
}

pub struct WriteFile;
impl Tool for WriteFile {
    fn name(&self) -> &'static str { "write_file" }
    fn description(&self) -> &'static str { "Write content to a file (path\\n---\\ncontent)." }
    fn run(&self, input: &str) -> Result<String, String> {
        let mut parts = input.splitn(2, "\n---\n");
        let path = parts.next().ok_or("missing path")?.trim();
        let content = parts.next().unwrap_or("");
        if let Some(parent) = Path::new(path).parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, content).map_err(|e| e.to_string())?;
        Ok(format!("wrote {}", path))
    }
}

pub struct Shell;
impl Tool for Shell {
    fn name(&self) -> &'static str { "shell" }
    fn description(&self) -> &'static str { "Run a shell command, return stdout+stderr." }
    fn run(&self, input: &str) -> Result<String, String> {
        let out = Command::new("cmd")
            .args(["/C", input.trim()])
            .output()
            .map_err(|e| e.to_string())?;
        let mut s = String::from_utf8_lossy(&out.stdout).to_string();
        s.push_str(&String::from_utf8_lossy(&out.stderr));
        if !out.status.success() {
            s.push_str(&format!("\n(exit {})", out.status));
        }
        Ok(s)
    }
}

pub fn builtin_tools() -> Vec<Box<dyn Tool>> {
    vec![Box::new(ReadFile), Box::new(ListDir), Box::new(WriteFile), Box::new(Shell)]
}
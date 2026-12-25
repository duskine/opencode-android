use std::process::Command;

#[derive(Debug, Clone)]
pub struct TerminalOutput { pub stdout: String, pub stderr: String, pub exit_code: i32 }

pub struct Terminal;
impl Terminal {
    pub fn run(shell: &str, cmd: &str) -> Result<TerminalOutput, String> {
        let out = Command::new(shell).arg("-c").arg(cmd).output().map_err(|e| e.to_string())?;
        Ok(TerminalOutput {
            stdout: String::from_utf8_lossy(&out.stdout).to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).to_string(),
            exit_code: out.status.code().unwrap_or(-1),
        })
    }
}
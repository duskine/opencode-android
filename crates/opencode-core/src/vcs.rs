use std::process::Command;

pub fn git_status(dir: &str) -> Result<String, String> {
    let out = Command::new("git").args(["-C", dir, "status", "--short"]).output().map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn git_diff(dir: &str) -> Result<String, String> {
    let out = Command::new("git").args(["-C", dir, "diff"]).output().map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}
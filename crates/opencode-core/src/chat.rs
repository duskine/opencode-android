use opencode_ai::{Client, Request, StreamEvent};
use opencode_ai::providers::openai::OpenAi;
use opencode_ai::tool::Tool;
use serde_json::json;

pub async fn stream_openai(prompt: &str, model_name: Option<&str>) -> anyhow::Result<String> {
    let client = Client::default_http();
    let model = OpenAi::from_env().model(model_name.unwrap_or("gpt-4.1-mini"));
    let mut stream = client.stream(Request::prompt(model, prompt)).await?;
    let mut out = String::new();
    while let Some(ev) = stream.next().await {
        if let StreamEvent::TextDelta(d) = ev? {
            out.push_str(&d.text);
        }
    }
    Ok(out)
}

/// Run an agent loop with native tool calling (OpenAI function calling).
pub async fn run_agent_native(prompt: &str) -> anyhow::Result<String> {
    let client = Client::default_http();
    let model = OpenAi::from_env().model("gpt-4.1-mini");

    let read_tool = Tool::raw(
        "read_file",
        "Read a UTF-8 file by path.",
        json!({"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}),
    )
    .execute(|input, _ctx| async move {
        let path = input.get("path").and_then(|v| v.as_str()).unwrap_or("");
        match std::fs::read_to_string(path) {
            Ok(s) => Ok(serde_json::json!({"content": s})),
            Err(e) => Ok(serde_json::json!({"error": e.to_string()})),
        }
    });

    let list_tool = Tool::raw(
        "list_dir",
        "List entries in a directory.",
        json!({"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}),
    )
    .execute(|input, _ctx| async move {
        let path = input.get("path").and_then(|v| v.as_str()).unwrap_or("");
        match std::fs::read_dir(path) {
            Ok(entries) => {
                let mut out = String::new();
                for e in entries.flatten() { out.push_str(&format!("{}\n", e.path().display())); }
                Ok(serde_json::json!({"entries": out}))
            }
            Err(e) => Ok(serde_json::json!({"error": e.to_string()})),
        }
    });

    let write_tool = Tool::raw(
        "write_file",
        "Write content to a file.",
        json!({"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]}),
    )
    .execute(|input, _ctx| async move {
        let path = input.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let content = input.get("content").and_then(|v| v.as_str()).unwrap_or("");
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(path, content) {
            Ok(_) => Ok(serde_json::json!({"ok": true})),
            Err(e) => Ok(serde_json::json!({"error": e.to_string()})),
        }
    });

    let collected = client
        .agent_loop(Request::prompt(model, prompt))
        .tool(read_tool)
        .tool(list_tool)
        .tool(write_tool)
        .tool(Tool::raw(
            "grep",
            "Search file contents for a pattern.",
            json!({"type":"object","properties":{"pattern":{"type":"string"},"path":{"type":"string"}},"required":["pattern"]}),
        )
        .execute(|input, _ctx| async move {
            let pat = input.get("pattern").and_then(|v| v.as_str()).unwrap_or("");
            let path = input.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let mut out = String::new();
            fn walk(dir: &std::path::Path, pat: &str, out: &mut String) {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if p.is_dir() { walk(&p, pat, out); }
                        else if let Ok(s) = std::fs::read_to_string(&p) {
                            for (i, line) in s.lines().enumerate() {
                                if line.contains(pat) {
                                    out.push_str(&format!("{}:{}:{}\n", p.display(), i+1, line));
                                }
                            }
                        }
                    }
                }
            }
            walk(std::path::Path::new(path), pat, &mut out);
            Ok(serde_json::json!({"matches": out}))
        }))
        .tool(Tool::raw(
            "find",
            "Find files by name substring.",
            json!({"type":"object","properties":{"name":{"type":"string"},"path":{"type":"string"}},"required":["name"]}),
        )
        .execute(|input, _ctx| async move {
            let name = input.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let path = input.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let mut out = String::new();
            fn walk(dir: &std::path::Path, name: &str, out: &mut String) {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if p.file_name().and_then(|n| n.to_str()).map(|n| n.contains(name)).unwrap_or(false) {
                            out.push_str(&format!("{}\n", p.display()));
                        }
                        if p.is_dir() { walk(&p, name, out); }
                    }
                }
            }
            walk(std::path::Path::new(path), name, &mut out);
            Ok(serde_json::json!({"files": out}))
        }))
        .tool(Tool::raw(
            "shell",
            "Run a shell command.",
            json!({"type":"object","properties":{"command":{"type":"string"}},"required":["command"]}),
        )
        .execute(|input, _ctx| async move {
            let cmd = input.get("command").and_then(|v| v.as_str()).unwrap_or("");
            let out = std::process::Command::new("sh").arg("-c").arg(cmd).output();
            match out {
                Ok(o) => Ok(serde_json::json!({"stdout": String::from_utf8_lossy(&o.stdout), "stderr": String::from_utf8_lossy(&o.stderr), "exit": o.status.code()})),
                Err(e) => Ok(serde_json::json!({"error": e.to_string()})),
            }
        }))
        .collect()
        .await?;
    Ok(collected.message.text())
}
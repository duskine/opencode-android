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
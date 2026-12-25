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

    let collected = client
        .agent_loop(Request::prompt(model, prompt))
        .tool(read_tool)
        .collect()
        .await?;
    Ok(collected.message.text())
}
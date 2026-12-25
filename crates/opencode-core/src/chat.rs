use opencode_ai::{Client, Request, StreamEvent};
use opencode_ai::providers::openai::OpenAi;

/// Minimal streaming chat helper over OpenAI (default provider).
/// Uses `opencode-ai` default features — no `websocket`/`full`.
pub async fn stream_openai(prompt: &str) -> anyhow::Result<String> {
    let client = Client::default_http();
    let model = OpenAi::from_env().model("gpt-4.1-mini");
    let mut stream = client.stream(Request::prompt(model, prompt)).await?;
    let mut out = String::new();
    while let Some(ev) = stream.next().await {
        if let StreamEvent::TextDelta(d) = ev? {
            out.push_str(&d.text);
        }
    }
    Ok(out)
}
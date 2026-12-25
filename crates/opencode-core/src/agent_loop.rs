use crate::chat;
use crate::dispatch::Dispatcher;

/// Run an agent turn using native LLM tool-calling (opencode-ai agent_loop).
pub async fn run_agent_native(user_message: &str) -> anyhow::Result<String> {
    chat::run_agent_native(user_message).await
}

/// Run a named tool through the permission-gated dispatcher.
pub fn execute_tool(name: &str, input: &str) -> Result<String, String> {
    Dispatcher::new().run(name, input)
}

/// Parse a tool call of the form:
///   TOOL_CALL: <name>
///   INPUT: <input>
fn parse_tool_call(text: &str) -> Option<(String, String)> {
    let name = text.lines().find_map(|l| l.strip_prefix("TOOL_CALL:").map(|s| s.trim().to_string()))?;
    let input = text
        .split_once("INPUT:")
        .map(|(_, rest)| rest.trim().to_string())
        .unwrap_or_default();
    Some((name, input))
}

/// Multi-turn agent loop (prompt-based tool calling).
pub async fn run_agent(user_message: &str, max_turns: usize) -> anyhow::Result<String> {
    let dispatcher = Dispatcher::new();
    let tool_list = dispatcher.tool_names().join(", ");
    let mut history = format!(
        "You are OpenCode on Android. Available tools: {tool_list}.\n\
         To call a tool, output exactly:\nTOOL_CALL: <name>\nINPUT: <input>\n\
         User: {user_message}\n"
    );
    for _ in 0..max_turns {
        let prompt = format!("{history}Assistant:");
        let reply = chat::stream_openai(&prompt, None).await?;
        history.push_str(&format!("Assistant: {reply}\n"));
        if let Some((name, input)) = parse_tool_call(&reply) {
            let result = execute_tool(&name, &input).unwrap_or_else(|e| format!("ERROR: {e}"));
            history.push_str(&format!("TOOL_RESULT ({name}): {result}\n"));
        } else {
            return Ok(reply);
        }
    }
    Ok("max turns reached".into())
}

/// Single-shot convenience.
pub async fn run_once(user_message: &str) -> anyhow::Result<String> {
    run_agent(user_message, 1).await
}
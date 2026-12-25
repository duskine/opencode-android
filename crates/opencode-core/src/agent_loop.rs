use crate::dispatch::Dispatcher;
use crate::chat;

/// Minimal agent loop (prompt-based tools).
/// 1. Build a system prompt listing available tools.
/// 2. Stream a response from the model.
/// 3. (Future) parse tool calls, dispatch, feed results back.
pub async fn run_once(user_message: &str) -> anyhow::Result<String> {
    let dispatcher = Dispatcher::new();
    let tool_list = dispatcher.tool_names().join(", ");
    let prompt = format!(
        "You are OpenCode on Android. Available tools: {tool_list}.\n\
         User: {user_message}\n\
         Assistant:"
    );
    chat::stream_openai(&prompt).await
}
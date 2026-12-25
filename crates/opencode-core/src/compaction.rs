/// Context compaction helpers (placeholder).
pub fn should_compact(tokens: usize, limit: usize) -> bool {
    tokens > (limit as f64 * 0.8) as usize
}

pub fn compact_text(text: &str, max_chars: usize) -> String {
    if text.len() <= max_chars { return text.to_string(); }
    let mut out = text[..max_chars].to_string();
    out.push_str("\n...[compacted]");
    out
}
#[derive(Debug, Clone)]
pub struct ModelRef {
    pub provider: String,
    pub model: String,
}

impl ModelRef {
    pub fn from_str(s: &str) -> Option<Self> {
        let mut parts = s.splitn(2, '/');
        let provider = parts.next()?.to_string();
        let model = parts.next()?.to_string();
        Some(Self { provider, model })
    }
}
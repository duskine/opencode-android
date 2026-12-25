use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub directory: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Session {
    pub fn new(id: impl Into<String>, directory: impl Into<String>) -> Self {
        let now = chrono_free_now();
        Self {
            id: id.into(),
            title: "New session".into(),
            directory: directory.into(),
            created_at: now,
            updated_at: now,
        }
    }
}

fn chrono_free_now() -> i64 {
    // Avoid a chrono dep for now; use std time.
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
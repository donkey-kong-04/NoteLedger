use serde::{Deserialize, Serialize};

/// Someone the user works with. A record for the user's own tracking only:
/// nothing is ever sent to them (no notification, no email).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub position: String,
    /// This person is the user. At most one person at a time.
    #[serde(default)]
    pub is_me: bool,
}

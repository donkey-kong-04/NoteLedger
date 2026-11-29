use serde::{Deserialize, Serialize};

/// A labelled URL attached to a category value. It shows on the card of every
/// project that carries the value, in the category's color.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueLink {
    pub id: i64,
    pub value_id: i64,
    pub label: String,
    pub url: String,
}

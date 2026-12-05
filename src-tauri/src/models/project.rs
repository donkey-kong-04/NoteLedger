use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub parent_id: Option<i64>,
    pub is_closed: bool,
    #[serde(default)]
    pub is_template: bool,
    /// Mandatory calendar date ('YYYY-MM-DD'); empty on insert means today.
    #[serde(default)]
    pub date: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub category1_ids: Vec<i64>,
    pub category2_ids: Vec<i64>,
    pub category3_ids: Vec<i64>,
    pub category4_ids: Vec<i64>,
    /// The people on the project. Saving sends the full list: people not on
    /// it are removed, new ones are added (see `ProjectMember`).
    pub members: Vec<ProjectMember>,
}

/// A person on a project. `position` and `added_date` are set by the server
/// when the person is added — their position at that moment, kept as is even
/// if the person's position changes later. Values sent by the client are
/// ignored: only `person_id` counts when saving.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMember {
    pub person_id: i64,
    #[serde(default)]
    pub position: String,
    /// 'YYYY-MM-DD', the day the person was added to the project.
    #[serde(default)]
    pub added_date: String,
}

use jiff::Timestamp;
use serde::Serialize;
use uuid::Uuid;

/// What a page may show of a project, including the moves the domain allows from here.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectResponseDto {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub status: &'static str,
    pub next_statuses: Vec<&'static str>,
    pub created_at: Timestamp,
}

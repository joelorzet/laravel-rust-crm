use jiff::Timestamp;
use uuid::Uuid;

use crate::modules::projects::domain::project_status::ProjectStatus;

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectState {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub status: ProjectStatus,
    pub organization_id: Uuid,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
}

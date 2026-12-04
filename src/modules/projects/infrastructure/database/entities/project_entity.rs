use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// The `projects` row. It never leaves its repository and mapper: everything else sees `Project`.
#[model(table = "projects")]
pub struct ProjectEntity {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub created_by: Option<u64>,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

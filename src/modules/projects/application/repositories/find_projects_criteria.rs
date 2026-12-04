use uuid::Uuid;

use crate::modules::projects::domain::project_status::ProjectStatus;

use crate::common::application::repositories::sort::Sort;

crate::sort_fields!(ProjectSortField {
    Name => "name",
    Status => "status",
    CreatedAt => "created_at",
});

#[derive(Clone, Debug, PartialEq)]
pub struct FindProjectsCriteria {
    pub organization_id: Uuid,
    pub page: u32,
    pub limit: u32,
    pub search: Option<String>,
    pub status: Option<ProjectStatus>,
    pub sort: Sort<ProjectSortField>,
}

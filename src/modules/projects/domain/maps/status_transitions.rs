use crate::modules::projects::domain::project_status::ProjectStatus;

/// The statuses a project in `from` may move to.
pub fn allowed_statuses(from: ProjectStatus) -> &'static [ProjectStatus] {
    match from {
        ProjectStatus::Draft => &[ProjectStatus::Active],
        ProjectStatus::Active => &[ProjectStatus::Archived],
        ProjectStatus::Archived => &[ProjectStatus::Active],
    }
}

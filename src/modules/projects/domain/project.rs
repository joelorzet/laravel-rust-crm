use jiff::Timestamp;
use uuid::Uuid;

use crate::modules::projects::domain::errors::project_error::ProjectError;
use crate::modules::projects::domain::maps::status_transitions::allowed_statuses;
use crate::modules::projects::domain::project_state::ProjectState;
use crate::modules::projects::domain::project_status::ProjectStatus;

/// A project owns its state: there are no setters, and every change goes through a method that can refuse.
#[derive(Clone, Debug, PartialEq)]
pub struct Project {
    state: ProjectState,
}

impl Project {
    pub fn create(
        organization_id: Uuid,
        name: &str,
        description: Option<String>,
        created_by: u64,
    ) -> Result<Self, ProjectError> {
        let name = name.trim();

        if name.is_empty() {
            return Err(ProjectError::NameRequired);
        }

        Ok(Self {
            state: ProjectState {
                id: Uuid::now_v7(),
                name: name.to_owned(),
                description: description.filter(|description| !description.trim().is_empty()),
                status: ProjectStatus::Draft,
                organization_id,
                created_by: Some(created_by),
                created_at: Timestamp::now(),
            },
        })
    }

    /// Rehydrates a project that was already valid when it was stored. Only mappers call it.
    pub fn from_state(state: ProjectState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &ProjectState {
        &self.state
    }

    pub fn id(&self) -> Uuid {
        self.state.id
    }

    pub fn name(&self) -> &str {
        &self.state.name
    }

    pub fn description(&self) -> Option<&str> {
        self.state.description.as_deref()
    }

    pub fn status(&self) -> ProjectStatus {
        self.state.status
    }

    pub fn organization_id(&self) -> Uuid {
        self.state.organization_id
    }

    pub fn created_at(&self) -> Timestamp {
        self.state.created_at
    }

    pub fn next_statuses(&self) -> &'static [ProjectStatus] {
        allowed_statuses(self.state.status)
    }

    pub fn is_archived(&self) -> bool {
        self.state.status == ProjectStatus::Archived
    }

    pub fn move_to(&mut self, status: ProjectStatus) -> Result<(), ProjectError> {
        let current = self.state.status;

        if current == status {
            return Ok(());
        }

        if !allowed_statuses(current).contains(&status) {
            return Err(ProjectError::Transition {
                from: current,
                to: status,
            });
        }

        self.state.status = status;

        Ok(())
    }
}

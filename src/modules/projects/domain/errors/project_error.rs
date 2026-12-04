use uuid::Uuid;

use crate::common::domain::errors::domain_error::{DomainError, ErrorKind};
use crate::modules::projects::domain::project_status::ProjectStatus;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ProjectError {
    #[error("Project {0} was not found")]
    NotFound(Uuid),
    #[error("A project named {0} already exists in this organization")]
    NameTaken(String),
    #[error("A project cannot move from {from} to {to}")]
    Transition { from: ProjectStatus, to: ProjectStatus },
    #[error("A project needs a name")]
    NameRequired,
    #[error("`{0}` is not a project status")]
    UnknownStatus(String),
}

impl DomainError for ProjectError {
    fn kind(&self) -> ErrorKind {
        match self {
            Self::NotFound(_) => ErrorKind::NotFound,
            Self::NameTaken(_) => ErrorKind::Conflict,
            Self::Transition { .. } | Self::NameRequired | Self::UnknownStatus(_) => ErrorKind::Unprocessable,
        }
    }
}

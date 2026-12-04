use crate::common::domain::errors::domain_error::{DomainError, ErrorKind};
use crate::common::domain::permission::Permission;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum AccessError {
    #[error("Your role does not allow you to {0}")]
    Denied(Permission),
}

impl DomainError for AccessError {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Forbidden
    }
}

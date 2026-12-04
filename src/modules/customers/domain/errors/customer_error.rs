use uuid::Uuid;

use crate::common::domain::errors::domain_error::{DomainError, ErrorKind};

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum CustomerError {
    #[error("Customer {0} was not found")]
    NotFound(Uuid),
    #[error("A customer needs a name")]
    NameRequired,
    #[error("{0} is not an email address")]
    InvalidEmail(String),
    #[error("`{0}` is not a customer status")]
    UnknownStatus(String),
}

impl DomainError for CustomerError {
    fn kind(&self) -> ErrorKind {
        match self {
            Self::NotFound(_) => ErrorKind::NotFound,
            Self::NameRequired | Self::InvalidEmail(_) | Self::UnknownStatus(_) => ErrorKind::Unprocessable,
        }
    }
}

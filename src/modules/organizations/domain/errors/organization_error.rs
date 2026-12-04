use crate::common::domain::errors::domain_error::{DomainError, ErrorKind};

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum OrganizationError {
    #[error("Organization {0} was not found")]
    NotFound(String),
    #[error("An organization needs a name")]
    NameRequired,
    #[error("No account is registered with {0}")]
    EmailNotRegistered(String),
    #[error("{0} is already a member")]
    AlreadyMember(String),
    #[error("That person is not a member of this organization")]
    NotAMember,
    #[error("You cannot change your own membership")]
    OwnMembership,
    #[error("Only an owner can grant, change or remove the {0} role")]
    OwnerRequired(String),
    #[error("An organization needs at least one owner")]
    LastOwner,
}

impl DomainError for OrganizationError {
    fn kind(&self) -> ErrorKind {
        match self {
            Self::NotFound(_) | Self::NotAMember => ErrorKind::NotFound,
            Self::AlreadyMember(_) => ErrorKind::Conflict,
            Self::OwnerRequired(_) => ErrorKind::Forbidden,
            Self::NameRequired | Self::EmailNotRegistered(_) | Self::OwnMembership | Self::LastOwner => {
                ErrorKind::Unprocessable
            }
        }
    }
}

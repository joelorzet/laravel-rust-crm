use std::error::Error;
use std::fmt;

use crate::common::domain::errors::domain_error::{DomainError, ErrorKind};

/// Why a service call did not complete: a rule refused it, or infrastructure failed underneath it.
#[derive(Debug)]
pub enum ServiceError {
    Rejected(Box<dyn DomainError>),
    Failed(Failure),
}

impl ServiceError {
    /// The broken rule's kind, or `None` when infrastructure failed.
    pub fn kind(&self) -> Option<ErrorKind> {
        match self {
            Self::Rejected(error) => Some(error.kind()),
            Self::Failed(_) => None,
        }
    }

    pub fn rejection<E: DomainError>(&self) -> Option<&E> {
        match self {
            Self::Rejected(error) => (&**error as &dyn Error).downcast_ref(),
            Self::Failed(_) => None,
        }
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rejected(error) => error.fmt(f),
            Self::Failed(failure) => failure.0.fmt(f),
        }
    }
}

impl Error for ServiceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Rejected(error) => error.source(),
            Self::Failed(failure) => Some(&*failure.0),
        }
    }
}

impl<E: DomainError> From<E> for ServiceError {
    fn from(error: E) -> Self {
        Self::Rejected(Box::new(error))
    }
}

impl From<Failure> for ServiceError {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

/// A repository or client that could not do its job, such as a database that is down.
///
/// It deliberately does not implement `Error`, so any error converts into it with `?`...
#[derive(Debug)]
pub struct Failure(pub Box<dyn Error + Send + Sync>);

impl<E: Into<Box<dyn Error + Send + Sync>>> From<E> for Failure {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

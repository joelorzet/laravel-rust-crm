use std::error::Error;

/// How a rule was broken. Each interface translates it for its own clients.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    NotFound,
    Conflict,
    Unprocessable,
    Forbidden,
}

pub trait DomainError: Error + Send + Sync + 'static {
    fn kind(&self) -> ErrorKind;
}

//! Where a service's errors become HTTP: the only place that knows both.

use laravel::validation::InvalidInput;

use crate::common::application::errors::service_error::ServiceError;
use crate::common::domain::errors::domain_error::ErrorKind;

pub fn rejection(error: ServiceError) -> laravel::Error {
    let status = match error.kind() {
        Some(ErrorKind::NotFound) => 404,
        Some(ErrorKind::Forbidden) => 403,
        Some(ErrorKind::Conflict) => 409,
        Some(ErrorKind::Unprocessable) => 422,
        None => return laravel::Error::from(error),
    };

    laravel::Error::new(status, error)
}

/// For a form: a rule the input broke shows beside `field` instead of on an error page.
pub fn invalid_on(field: &'static str) -> impl FnOnce(ServiceError) -> laravel::Error {
    move |error| match error.kind() {
        Some(ErrorKind::Conflict | ErrorKind::Unprocessable) => {
            let mut errors = InvalidInput::new();
            errors.add(field, error.to_string());

            errors.into()
        }
        _ => rejection(error),
    }
}

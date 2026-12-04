use crate::modules::customers::domain::errors::customer_error::CustomerError;

/// What we know about a customer, checked before it's stored.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomerDetails {
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub company: Option<String>,
    pub notes: Option<String>,
}

impl CustomerDetails {
    pub fn validated(self) -> Result<Self, CustomerError> {
        let name = self.name.trim().to_owned();

        if name.is_empty() {
            return Err(CustomerError::NameRequired);
        }

        let email = filled(self.email).map(|email| email.to_lowercase());

        if let Some(email) = &email
            && !is_email(email)
        {
            return Err(CustomerError::InvalidEmail(email.clone()));
        }

        Ok(Self {
            name,
            email,
            phone: filled(self.phone),
            company: filled(self.company),
            notes: filled(self.notes),
        })
    }
}

fn filled(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn is_email(value: &str) -> bool {
    value
        .split_once('@')
        .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'))
}

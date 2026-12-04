use std::fmt;
use std::str::FromStr;

use crate::modules::customers::domain::errors::customer_error::CustomerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CustomerStatus {
    Lead,
    Active,
    Churned,
}

impl CustomerStatus {
    pub const ALL: [Self; 3] = [Self::Lead, Self::Active, Self::Churned];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lead => "lead",
            Self::Active => "active",
            Self::Churned => "churned",
        }
    }
}

impl fmt::Display for CustomerStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CustomerStatus {
    type Err = CustomerError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == value)
            .ok_or_else(|| CustomerError::UnknownStatus(value.to_owned()))
    }
}

use jiff::Timestamp;
use uuid::Uuid;

use crate::modules::organizations::domain::errors::organization_error::OrganizationError;

/// A tenant. Everything a customer, product, order or project belongs to hangs off one.
#[derive(Clone, Debug, PartialEq)]
pub struct Organization {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
}

impl Organization {
    pub fn create(name: &str, slug: String) -> Result<Self, OrganizationError> {
        let name = name.trim();

        if name.is_empty() {
            return Err(OrganizationError::NameRequired);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            name: name.to_owned(),
            slug,
            created_at: Timestamp::now(),
        })
    }
}

/// Lowercase letters, digits and single dashes, so a slug is safe in a URL.
pub fn slugify(name: &str) -> String {
    let slug = name
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    if slug.is_empty() {
        "organization".to_owned()
    } else {
        slug
    }
}

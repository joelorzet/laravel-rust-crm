use std::sync::Arc;

use crate::common::application::errors::service_error::ServiceError;
use crate::common::domain::actor::Actor;
use crate::modules::organizations::application::repositories::organization_repository::OrganizationRepository;
use crate::modules::organizations::domain::errors::organization_error::OrganizationError;
use crate::modules::organizations::domain::membership::Membership;
use crate::modules::organizations::domain::organization::{Organization, slugify};

pub struct OrganizationsService {
    organizations: Arc<dyn OrganizationRepository>,
}

impl OrganizationsService {
    pub fn new(organizations: Arc<dyn OrganizationRepository>) -> Self {
        Self { organizations }
    }

    /// Creates an organization with `owner_id` as its first owner.
    pub async fn create(&self, name: &str, owner_id: u64) -> Result<Organization, ServiceError> {
        let slug = self.free_slug(&slugify(name)).await?;
        let organization = Organization::create(name, slug)?;

        Ok(self.organizations.create(&organization, owner_id).await?)
    }

    pub async fn memberships_of(&self, user_id: u64) -> Result<Vec<Membership>, ServiceError> {
        Ok(self.organizations.find_memberships(user_id).await?)
    }

    /// The organization behind `slug` and the caller's role in it. Someone who isn't a member
    /// is told it doesn't exist, so tenants can't discover each other.
    pub async fn member_of(&self, slug: &str, user_id: u64) -> Result<(Membership, Actor), ServiceError> {
        let membership = self
            .organizations
            .find_membership(slug, user_id)
            .await?
            .ok_or_else(|| OrganizationError::NotFound(slug.to_owned()))?;

        let actor = Actor {
            user_id,
            organization_id: membership.organization.id,
            role: membership.role,
        };

        Ok((membership, actor))
    }

    async fn free_slug(&self, base: &str) -> Result<String, ServiceError> {
        let mut slug = base.to_owned();
        let mut suffix = 2;

        while self.organizations.slug_exists(&slug).await? {
            slug = format!("{base}-{suffix}");
            suffix += 1;
        }

        Ok(slug)
    }
}

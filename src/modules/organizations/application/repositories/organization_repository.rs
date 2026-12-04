use async_trait::async_trait;

use crate::common::application::errors::service_error::Failure;
use crate::modules::organizations::domain::membership::Membership;
use crate::modules::organizations::domain::organization::Organization;

#[async_trait]
pub trait OrganizationRepository: Send + Sync {
    /// Stores the organization and makes `owner_id` its first owner, together.
    async fn create(&self, organization: &Organization, owner_id: u64) -> Result<Organization, Failure>;
    async fn slug_exists(&self, slug: &str) -> Result<bool, Failure>;
    async fn find_membership(&self, slug: &str, user_id: u64) -> Result<Option<Membership>, Failure>;
    async fn find_memberships(&self, user_id: u64) -> Result<Vec<Membership>, Failure>;
}

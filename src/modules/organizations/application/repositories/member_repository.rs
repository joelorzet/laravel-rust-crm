use async_trait::async_trait;
use uuid::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::role::Role;
use crate::modules::organizations::domain::member::Member;

#[async_trait]
pub trait MemberRepository: Send + Sync {
    async fn find_many(&self, organization_id: Uuid) -> Result<Vec<Member>, Failure>;
    async fn find(&self, organization_id: Uuid, user_id: u64) -> Result<Option<Member>, Failure>;
    async fn count_with_role(&self, organization_id: Uuid, role: Role) -> Result<u64, Failure>;
    async fn add(&self, organization_id: Uuid, user_id: u64, role: Role) -> Result<(), Failure>;
    async fn update_role(&self, organization_id: Uuid, user_id: u64, role: Role) -> Result<(), Failure>;
    async fn remove(&self, organization_id: Uuid, user_id: u64) -> Result<(), Failure>;
}

use async_trait::async_trait;
use laravel::container::singleton;
use laravel::model::joined;
use laravel::str::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::role::Role;
use crate::modules::organizations::application::mappers::member_mapper::MemberMapper;
use crate::modules::organizations::application::repositories::member_repository::MemberRepository;
use crate::modules::organizations::domain::member::Member;
use crate::modules::organizations::infrastructure::database::entities::organization_entity::OrganizationEntity;
use crate::modules::organizations::infrastructure::database::entities::organization_member_entity::OrganizationMemberEntity;

pub struct MemberPostgresRepository;

#[singleton(as = dyn MemberRepository)]
async fn member_postgres_repository() -> laravel::Result<MemberPostgresRepository> {
    Ok(MemberPostgresRepository)
}

#[async_trait]
impl MemberRepository for MemberPostgresRepository {
    async fn find_many(&self, organization_id: Uuid) -> Result<Vec<Member>, Failure> {
        organization(organization_id)
            .await?
            .members()
            .joined()
            .query(|members| members.order_by(OrganizationMemberEntity::created_at.asc()))
            .get()
            .await?
            .iter()
            .map(|member| MemberMapper::to_member(member, &member.join))
            .collect()
    }

    async fn find(&self, organization_id: Uuid, user_id: u64) -> Result<Option<Member>, Failure> {
        let member = organization(organization_id)
            .await?
            .members()
            .joined()
            .find(user_id)
            .await?;

        member
            .as_ref()
            .map(|member| MemberMapper::to_member(member, &member.join))
            .transpose()
    }

    async fn count_with_role(&self, organization_id: Uuid, role: Role) -> Result<u64, Failure> {
        let count = organization(organization_id)
            .await?
            .members()
            .query()
            .filter(OrganizationMemberEntity::role.eq(role.as_str()))
            .count()
            .await?;

        Ok(count as u64)
    }

    async fn add(&self, organization_id: Uuid, user_id: u64, role: Role) -> Result<(), Failure> {
        organization(organization_id)
            .await?
            .members()
            .attach((user_id, joined!(OrganizationMemberEntity { role: role.as_str() })))
            .await?;

        Ok(())
    }

    async fn update_role(&self, organization_id: Uuid, user_id: u64, role: Role) -> Result<(), Failure> {
        organization(organization_id)
            .await?
            .members()
            .update_join_row(user_id, joined!(OrganizationMemberEntity { role: role.as_str() }))
            .await?;

        Ok(())
    }

    async fn remove(&self, organization_id: Uuid, user_id: u64) -> Result<(), Failure> {
        organization(organization_id).await?.members().detach(user_id).await?;

        Ok(())
    }
}

async fn organization(id: Uuid) -> Result<OrganizationEntity, Failure> {
    Ok(OrganizationEntity::find(id)
        .await?
        .ok_or("the organization row is missing")?)
}

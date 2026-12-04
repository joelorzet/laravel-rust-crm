use async_trait::async_trait;
use laravel::container::singleton;
use laravel::db;
use laravel::model::{create, joined};

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::role::Role;
use crate::modules::organizations::application::mappers::organization_mapper::OrganizationMapper;
use crate::modules::organizations::application::repositories::organization_repository::OrganizationRepository;
use crate::modules::organizations::domain::membership::Membership;
use crate::modules::organizations::domain::organization::Organization;
use crate::modules::organizations::infrastructure::database::entities::organization_entity::OrganizationEntity;
use crate::modules::organizations::infrastructure::database::entities::organization_member_entity::OrganizationMemberEntity;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

pub struct OrganizationPostgresRepository;

#[singleton(as = dyn OrganizationRepository)]
async fn organization_postgres_repository() -> laravel::Result<OrganizationPostgresRepository> {
    Ok(OrganizationPostgresRepository)
}

#[async_trait]
impl OrganizationRepository for OrganizationPostgresRepository {
    async fn create(&self, organization: &Organization, owner_id: u64) -> Result<Organization, Failure> {
        let entity = db::transaction(async |_| {
            let entity = create!(OrganizationEntity {
                id: organization.id,
                name: &organization.name,
                slug: &organization.slug,
                created_at: organization.created_at,
            })
            .await?;

            entity
                .members()
                .attach((
                    owner_id,
                    joined!(OrganizationMemberEntity {
                        role: Role::Owner.as_str(),
                    }),
                ))
                .await?;

            Ok(entity)
        })
        .await?;

        Ok(OrganizationMapper::to_organization(entity))
    }

    async fn slug_exists(&self, slug: &str) -> Result<bool, Failure> {
        Ok(OrganizationEntity::query()
            .filter(OrganizationEntity::slug.eq(slug))
            .exists()
            .await?)
    }

    async fn find_membership(&self, slug: &str, user_id: u64) -> Result<Option<Membership>, Failure> {
        let Some(organization) = OrganizationEntity::first_where(OrganizationEntity::slug.eq(slug)).await? else {
            return Ok(None);
        };
        let Some(member) = organization.members().joined().find(user_id).await? else {
            return Ok(None);
        };

        Ok(Some(Membership {
            role: member.join.role.parse()?,
            organization: OrganizationMapper::to_organization(organization),
        }))
    }

    async fn find_memberships(&self, user_id: u64) -> Result<Vec<Membership>, Failure> {
        let Some(user) = UserEntity::find(user_id).await? else {
            return Ok(Vec::new());
        };

        user.organizations()
            .joined()
            .query(|organizations| organizations.order_by(OrganizationEntity::name.asc()))
            .get()
            .await?
            .into_iter()
            .map(|organization| {
                Ok(Membership {
                    role: organization.join.role.parse()?,
                    organization: OrganizationMapper::to_organization(organization.model),
                })
            })
            .collect()
    }
}

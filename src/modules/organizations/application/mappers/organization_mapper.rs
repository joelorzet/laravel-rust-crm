use crate::common::domain::permission::Permission;
use crate::modules::organizations::domain::membership::Membership;
use crate::modules::organizations::domain::organization::Organization;
use crate::modules::organizations::infrastructure::database::entities::organization_entity::OrganizationEntity;
use crate::modules::organizations::interfaces::controllers::dtos::organization_response_dto::OrganizationResponseDto;

pub struct OrganizationMapper;

impl OrganizationMapper {
    pub fn to_organization(entity: OrganizationEntity) -> Organization {
        Organization {
            id: entity.id,
            name: entity.name,
            slug: entity.slug,
            created_at: entity.created_at,
        }
    }

    pub fn to_response_dto(membership: &Membership) -> OrganizationResponseDto {
        OrganizationResponseDto {
            id: membership.organization.id,
            name: membership.organization.name.clone(),
            slug: membership.organization.slug.clone(),
            role: membership.role.as_str(),
            permissions: Permission::ALL
                .into_iter()
                .filter(|permission| membership.role.can(*permission))
                .map(Permission::as_str)
                .collect(),
        }
    }
}

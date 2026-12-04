//! Builders that put the app in a known state through its own services, as a user would.

use crate::common::domain::actor::Actor;
use crate::common::domain::role::Role;
use crate::modules::organizations::application::services::members_service::MembersService;
use crate::modules::organizations::application::services::organizations_service::OrganizationsService;
use crate::modules::organizations::domain::organization::Organization;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

pub struct Tenant {
    pub organization: Organization,
    pub owner: UserEntity,
}

impl Tenant {
    pub async fn create(name: &str) -> laravel::Result<Self> {
        let owner = UserEntity::factory().create().await?;
        let organizations = laravel::resolve::<OrganizationsService>().await?;
        let organization = organizations.create(name, owner.id).await?;

        Ok(Self { organization, owner })
    }

    pub fn actor(&self, user: &UserEntity, role: Role) -> Actor {
        Actor {
            user_id: user.id,
            organization_id: self.organization.id,
            role,
        }
    }

    pub fn owner_actor(&self) -> Actor {
        self.actor(&self.owner, Role::Owner)
    }

    /// A new user who belongs to this organization with `role`.
    pub async fn member(&self, role: Role) -> laravel::Result<UserEntity> {
        let user = UserEntity::factory().create().await?;
        let members = laravel::resolve::<MembersService>().await?;
        members.add(&self.owner_actor(), &user.email, role).await?;

        Ok(user)
    }

    pub fn path(&self, rest: &str) -> String {
        format!("/orgs/{}{rest}", self.organization.slug)
    }
}

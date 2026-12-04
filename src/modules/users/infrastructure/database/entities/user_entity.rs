use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::modules::organizations::infrastructure::database::entities::organization_entity::OrganizationEntity;
use crate::modules::organizations::infrastructure::database::entities::organization_member_entity::OrganizationMemberEntity;

/// The `users` row, which Laravel's session guard signs in.
#[model(table = "users")]
#[derive(Authenticatable)]
pub struct UserEntity {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(foreign_join_key = "user_id", related_join_key = "organization_id")]
    pub organizations: BelongsToMany<OrganizationEntity, OrganizationMemberEntity>,
}

#[factory(UserEntity)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<UserEntity> {
        create!(UserEntity {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}

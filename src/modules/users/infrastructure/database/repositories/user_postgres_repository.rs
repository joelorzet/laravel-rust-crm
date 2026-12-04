use async_trait::async_trait;
use laravel::container::singleton;

use crate::common::application::errors::service_error::Failure;
use crate::modules::users::application::mappers::user_mapper::UserMapper;
use crate::modules::users::application::repositories::user_repository::UserRepository;
use crate::modules::users::domain::user::User;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

pub struct UserPostgresRepository;

#[singleton(as = dyn UserRepository)]
async fn user_postgres_repository() -> laravel::Result<UserPostgresRepository> {
    Ok(UserPostgresRepository)
}

#[async_trait]
impl UserRepository for UserPostgresRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, Failure> {
        let entity = UserEntity::first_where(UserEntity::email.eq(email.trim().to_lowercase())).await?;

        Ok(entity.as_ref().map(UserMapper::to_user))
    }
}

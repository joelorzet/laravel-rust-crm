use crate::modules::users::domain::user::User;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

pub struct UserMapper;

impl UserMapper {
    pub fn to_user(entity: &UserEntity) -> User {
        User {
            id: entity.id,
            name: entity.name.clone(),
            email: entity.email.clone(),
        }
    }
}

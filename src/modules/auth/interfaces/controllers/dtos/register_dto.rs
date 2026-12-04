use laravel::hash::Password;

use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

#[laravel::input]
#[validate(anyone)]
pub struct RegisterDto {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(UserEntity::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::modules::auth::interfaces::controllers::dtos::register_dto::RegisterDto;
use crate::modules::organizations::interfaces::controllers::organizations_controller;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

pub async fn create() -> Page {
    inertia::render("auth/Register", props! {})
}

pub async fn store(auth: Auth<UserEntity>, Valid(dto): Valid<RegisterDto>) -> laravel::Result<Redirect> {
    let user = create!(UserEntity {
        name: &dto.name,
        email: &dto.email,
        password: &dto.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(organizations_controller::index))
}

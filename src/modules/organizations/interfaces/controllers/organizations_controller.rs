use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::common::interfaces::filters::domain_error_filter::{invalid_on, rejection};
use crate::modules::organizations::application::mappers::organization_mapper::OrganizationMapper;
use crate::modules::organizations::application::services::organizations_service::OrganizationsService;
use crate::modules::organizations::interfaces::controllers::dtos::create_organization_dto::CreateOrganizationDto;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<UserEntity>,
    organizations: Inject<OrganizationsService>,
) -> laravel::Result<inertia::Page> {
    let memberships = organizations.memberships_of(user.id).await.map_err(rejection)?;

    Ok(inertia::render(
        "Organizations/Index",
        props! {
            memberships => memberships.iter().map(OrganizationMapper::to_response_dto).collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<UserEntity>,
    organizations: Inject<OrganizationsService>,
    Valid(dto): Valid<CreateOrganizationDto>,
) -> laravel::Result<Redirect> {
    let organization = organizations
        .create(&dto.name, user.id)
        .await
        .map_err(invalid_on("name"))?;

    inertia::flash("toast", format!("Welcome to {}.", organization.name))?;

    Ok(Redirect::to(format!("/orgs/{}", organization.slug)))
}

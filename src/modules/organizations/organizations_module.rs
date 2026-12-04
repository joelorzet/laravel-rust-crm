//! The module file: wires the services to their repositories and registers the routes.

use laravel::auth::Authenticate;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::modules::organizations::application::repositories::member_repository::MemberRepository;
use crate::modules::organizations::application::repositories::organization_repository::OrganizationRepository;
use crate::modules::organizations::application::services::members_service::MembersService;
use crate::modules::organizations::application::services::organizations_service::OrganizationsService;
use crate::modules::organizations::interfaces::controllers::{members_controller, organizations_controller};
use crate::modules::users::application::repositories::user_repository::UserRepository;

#[singleton]
async fn organizations_service(
    organizations: Inject<dyn OrganizationRepository>,
) -> laravel::Result<OrganizationsService> {
    Ok(OrganizationsService::new(organizations.into()))
}

#[singleton]
async fn members_service(
    members: Inject<dyn MemberRepository>,
    users: Inject<dyn UserRepository>,
) -> laravel::Result<MembersService> {
    Ok(MembersService::new(members.into(), users.into()))
}

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/orgs", organizations_controller::index);
        route.post("/orgs", organizations_controller::store);

        route.get("/orgs/{organization}/members", members_controller::index);
        route.post("/orgs/{organization}/members", members_controller::store);
        route.put("/orgs/{organization}/members/{member}", members_controller::update);
        route.delete("/orgs/{organization}/members/{member}", members_controller::destroy);
    });
}

use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::request::Parts;
use laravel::prelude::*;
use serde::Deserialize;

use crate::common::domain::actor::Actor;
use crate::common::interfaces::filters::domain_error_filter::rejection;
use crate::modules::organizations::application::services::organizations_service::OrganizationsService;
use crate::modules::organizations::domain::membership::Membership;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

/// The signed-in user acting inside the organization named by the route's `{organization}`.
/// A controller that takes it can only run for a member, and passes `actor` to every service call.
pub struct CurrentMember {
    pub membership: Membership,
    pub actor: Actor,
}

impl CurrentMember {
    pub fn slug(&self) -> &str {
        &self.membership.organization.slug
    }
}

#[derive(Deserialize)]
struct OrganizationParams {
    organization: String,
}

impl<S: Send + Sync> FromRequestParts<S> for CurrentMember {
    type Rejection = laravel::Error;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> laravel::Result<Self> {
        let Authenticated(user) = Authenticated::<UserEntity>::from_request_parts(parts, state).await?;
        let Params(params) = Params::<OrganizationParams>::from_request_parts(parts, state).await?;

        let organizations = laravel::resolve::<OrganizationsService>().await?;
        let (membership, actor) = organizations
            .member_of(&params.organization, user.id)
            .await
            .map_err(rejection)?;

        Ok(Self { membership, actor })
    }
}

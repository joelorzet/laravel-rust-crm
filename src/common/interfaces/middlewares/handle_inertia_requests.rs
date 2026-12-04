use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::common::interfaces::filters::domain_error_filter::rejection;
use crate::modules::organizations::application::mappers::organization_mapper::OrganizationMapper;
use crate::modules::organizations::application::services::organizations_service::OrganizationsService;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<UserEntity> = request.user().await?;

        let memberships = match &user {
            Some(user) => {
                let organizations = laravel::resolve::<OrganizationsService>().await?;

                organizations
                    .memberships_of(user.id)
                    .await
                    .map_err(rejection)?
                    .iter()
                    .map(OrganizationMapper::to_response_dto)
                    .collect()
            }
            None => Vec::new(),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            memberships => memberships,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

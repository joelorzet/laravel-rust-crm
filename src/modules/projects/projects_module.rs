//! The module file: decides what fills the service's repositories, and which routes reach its controllers.

use laravel::auth::Authenticate;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::modules::events::application::repositories::event_publisher_repository::EventPublisher;
use crate::modules::projects::application::repositories::project_repository::ProjectRepository;
use crate::modules::projects::application::services::projects_service::ProjectsService;
use crate::modules::projects::interfaces::controllers::{project_statuses_controller, projects_controller};

#[singleton]
async fn projects_service(
    projects: Inject<dyn ProjectRepository>,
    events: Inject<dyn EventPublisher>,
) -> laravel::Result<ProjectsService> {
    Ok(ProjectsService::new(projects.into(), events.into()))
}

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/orgs/{organization}/projects", projects_controller::index);
        route.post("/orgs/{organization}/projects", projects_controller::store);
        route.get("/orgs/{organization}/projects/{project}", projects_controller::show);
        route.delete("/orgs/{organization}/projects/{project}", projects_controller::destroy);
        route.put(
            "/orgs/{organization}/projects/{project}/status",
            project_statuses_controller::update,
        );
    });
}

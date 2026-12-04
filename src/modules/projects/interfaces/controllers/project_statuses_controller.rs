use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Deserialize;
use uuid::Uuid;

use crate::common::interfaces::filters::domain_error_filter::invalid_on;
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;
use crate::modules::projects::application::services::projects_service::ProjectsService;
use crate::modules::projects::domain::project_status::ProjectStatus;
use crate::modules::projects::interfaces::controllers::dtos::change_project_status_dto::ChangeProjectStatusDto;

#[derive(Deserialize)]
pub struct ProjectParams {
    project: Uuid,
}

pub async fn update(
    current: CurrentMember,
    projects: Inject<ProjectsService>,
    Params(params): Params<ProjectParams>,
    Valid(dto): Valid<ChangeProjectStatusDto>,
) -> laravel::Result<Redirect> {
    let Ok(status) = dto.status.parse::<ProjectStatus>() else {
        invalid!(status => "Choose a valid status.");
    };

    let project = projects
        .change_status(&current.actor, params.project, status)
        .await
        .map_err(invalid_on("status"))?;

    inertia::flash("toast", format!("{} is now {}.", project.name(), project.status()))?;

    Ok(Redirect::to(format!(
        "/orgs/{}/projects/{}",
        current.slug(),
        project.id()
    )))
}

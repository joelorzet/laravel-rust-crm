use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::common::application::repositories::sort::{Sort, SortDirection};
use crate::common::interfaces::filters::domain_error_filter::{invalid_on, rejection};
use crate::common::interfaces::responses::pagination::{PER_PAGE, pagination};
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;
use crate::modules::projects::application::mappers::project_mapper::ProjectMapper;
use crate::modules::projects::application::repositories::find_projects_criteria::{
    FindProjectsCriteria, ProjectSortField,
};
use crate::modules::projects::application::services::projects_service::ProjectsService;
use crate::modules::projects::domain::project_status::ProjectStatus;
use crate::modules::projects::interfaces::controllers::dtos::create_project_dto::CreateProjectDto;
use crate::modules::projects::interfaces::controllers::dtos::list_projects_query_dto::ListProjectsQueryDto;

#[derive(Deserialize)]
pub struct ProjectParams {
    project: Uuid,
}

pub async fn index(
    current: CurrentMember,
    projects: Inject<ProjectsService>,
    Query(query): Query<ListProjectsQueryDto>,
) -> laravel::Result<inertia::Page> {
    let search = Some(query.search.trim()).filter(|search| !search.is_empty());
    let status = query
        .status
        .as_deref()
        .and_then(|status| status.parse::<ProjectStatus>().ok());

    let sort = Sort::parse(
        query.sort.as_deref(),
        query.direction.as_deref(),
        Sort::new(ProjectSortField::CreatedAt, SortDirection::Desc),
    );

    let criteria = FindProjectsCriteria {
        organization_id: current.actor.organization_id,
        page: query.page,
        limit: PER_PAGE,
        sort,
        search: search.map(str::to_owned),
        status,
    };
    let page = projects.find_many(&current.actor, criteria).await.map_err(rejection)?;

    Ok(inertia::render(
        "Projects/Index",
        props! {
            projects => page.items.iter().map(ProjectMapper::to_response_dto).collect::<Vec<_>>(),
            pagination => pagination(query.page, page.total),
            filters => json!({ "search": search, "status": status.map(ProjectStatus::as_str), "sort": sort.field.as_str(), "direction": sort.direction.as_str() }),
            statuses => ProjectStatus::ALL.map(ProjectStatus::as_str),
        },
    ))
}

pub async fn store(
    current: CurrentMember,
    projects: Inject<ProjectsService>,
    Valid(dto): Valid<CreateProjectDto>,
) -> laravel::Result<Redirect> {
    let project = projects
        .create(&current.actor, &dto.name, dto.description)
        .await
        .map_err(invalid_on("name"))?;

    inertia::flash("toast", format!("Created {}.", project.name()))?;

    Ok(Redirect::to(format!(
        "/orgs/{}/projects/{}",
        current.slug(),
        project.id()
    )))
}

pub async fn show(
    current: CurrentMember,
    projects: Inject<ProjectsService>,
    Params(params): Params<ProjectParams>,
) -> laravel::Result<inertia::Page> {
    let project = projects
        .find_by_id(&current.actor, params.project)
        .await
        .map_err(rejection)?;

    Ok(inertia::render(
        "Projects/Show",
        props! { project => ProjectMapper::to_response_dto(&project) },
    ))
}

pub async fn destroy(
    current: CurrentMember,
    projects: Inject<ProjectsService>,
    Params(params): Params<ProjectParams>,
) -> laravel::Result<Redirect> {
    projects
        .remove(&current.actor, params.project)
        .await
        .map_err(rejection)?;

    inertia::flash("toast", "Project deleted.")?;

    Ok(Redirect::to(format!("/orgs/{}/projects", current.slug())))
}

use crate::common::application::errors::service_error::Failure;
use crate::modules::projects::domain::project::Project;
use crate::modules::projects::domain::project_state::ProjectState;
use crate::modules::projects::infrastructure::database::entities::project_entity::ProjectEntity;
use crate::modules::projects::interfaces::controllers::dtos::project_response_dto::ProjectResponseDto;

pub struct ProjectMapper;

impl ProjectMapper {
    pub fn to_project(entity: ProjectEntity) -> Result<Project, Failure> {
        Ok(Project::from_state(ProjectState {
            id: entity.id,
            name: entity.name,
            description: entity.description,
            status: entity.status.parse()?,
            organization_id: entity.organization_id,
            created_by: entity.created_by,
            created_at: entity.created_at,
        }))
    }

    pub fn to_response_dto(project: &Project) -> ProjectResponseDto {
        ProjectResponseDto {
            id: project.id(),
            name: project.name().to_owned(),
            description: project.description().map(str::to_owned),
            status: project.status().as_str(),
            next_statuses: project.next_statuses().iter().map(|status| status.as_str()).collect(),
            created_at: project.created_at(),
        }
    }
}

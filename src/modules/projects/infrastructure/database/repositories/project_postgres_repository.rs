use async_trait::async_trait;
use laravel::container::singleton;
use laravel::model::{create, update};
use laravel::str::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::page::Page;
use crate::common::infrastructure::database::ordering::ordered;
use crate::modules::projects::application::mappers::project_mapper::ProjectMapper;
use crate::modules::projects::application::repositories::find_projects_criteria::{
    FindProjectsCriteria, ProjectSortField,
};
use crate::modules::projects::application::repositories::project_repository::ProjectRepository;
use crate::modules::projects::domain::project::Project;
use crate::modules::projects::infrastructure::database::entities::project_entity::ProjectEntity;

pub struct ProjectPostgresRepository;

#[singleton(as = dyn ProjectRepository)]
async fn project_postgres_repository() -> laravel::Result<ProjectPostgresRepository> {
    Ok(ProjectPostgresRepository)
}

#[async_trait]
impl ProjectRepository for ProjectPostgresRepository {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Project>, Failure> {
        let entity = ProjectEntity::query()
            .filter(ProjectEntity::organization_id.eq(organization_id))
            .filter(ProjectEntity::id.eq(id) & ProjectEntity::deleted_at.is_null())
            .first()
            .await?;

        entity.map(ProjectMapper::to_project).transpose()
    }

    async fn name_taken(&self, organization_id: Uuid, name: &str) -> Result<bool, Failure> {
        Ok(ProjectEntity::query()
            .filter(ProjectEntity::organization_id.eq(organization_id))
            .filter(ProjectEntity::name.eq(name))
            .filter(ProjectEntity::deleted_at.is_null())
            .exists()
            .await?)
    }

    async fn find_many(&self, criteria: &FindProjectsCriteria) -> Result<Page<Project>, Failure> {
        let query = ProjectEntity::query()
            .filter(ProjectEntity::organization_id.eq(criteria.organization_id))
            .filter(ProjectEntity::deleted_at.is_null())
            .when_some(criteria.status, |query, status| {
                query.filter(ProjectEntity::status.eq(status.as_str()))
            })
            .when_some(criteria.search.as_deref(), |query, search| {
                query.filter(ProjectEntity::name.contains(search))
            });

        let total = query.clone().count().await?;
        let entities = query
            .order_by(match criteria.sort.field {
                ProjectSortField::Name => ordered(ProjectEntity::name, criteria.sort.direction),
                ProjectSortField::Status => ordered(ProjectEntity::status, criteria.sort.direction),
                ProjectSortField::CreatedAt => ordered(ProjectEntity::created_at, criteria.sort.direction),
            })
            .order_by(ProjectEntity::id.asc())
            .for_page(criteria.page.into(), criteria.limit.into())
            .get()
            .await?;

        let items = entities
            .into_iter()
            .map(ProjectMapper::to_project)
            .collect::<Result<_, _>>()?;

        Ok(Page {
            items,
            total: total as u64,
        })
    }

    async fn create(&self, project: &Project) -> Result<Project, Failure> {
        let entity = create!(ProjectEntity {
            id: project.id(),
            organization_id: project.organization_id(),
            created_by: project.state().created_by,
            name: project.name(),
            description: project.description().map(str::to_owned),
            status: project.status().as_str(),
            created_at: project.created_at(),
        })
        .await?;

        ProjectMapper::to_project(entity)
    }

    async fn save(&self, project: &Project) -> Result<Project, Failure> {
        let mut entity = ProjectEntity::find(project.id())
            .await?
            .ok_or("the project row is missing")?;

        update!(entity {
            name: project.name(),
            description: project.description().map(str::to_owned),
            status: project.status().as_str(),
        })
        .await?;

        ProjectMapper::to_project(entity)
    }

    async fn soft_delete(&self, organization_id: Uuid, id: Uuid) -> Result<(), Failure> {
        update!(ProjectEntity::query()
            .filter(ProjectEntity::organization_id.eq(organization_id))
            .filter(ProjectEntity::id.eq(id)) {
            deleted_at: laravel::now(),
        })
        .await?;

        Ok(())
    }
}

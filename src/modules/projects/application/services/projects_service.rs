use std::sync::Arc;

use serde_json::json;
use uuid::Uuid;

use crate::common::application::errors::service_error::ServiceError;
use crate::common::domain::actor::Actor;
use crate::common::domain::page::Page;
use crate::common::domain::permission::Permission;
use crate::modules::events::application::repositories::event_publisher_repository::EventPublisher;
use crate::modules::projects::application::repositories::find_projects_criteria::FindProjectsCriteria;
use crate::modules::projects::application::repositories::project_repository::ProjectRepository;
use crate::modules::projects::domain::errors::project_error::ProjectError;
use crate::modules::projects::domain::project::Project;
use crate::modules::projects::domain::project_status::ProjectStatus;
use crate::modules::projects::domain::project_topic::ProjectTopic;

/// Each operation checks the actor's role, lets the domain decide, the repository record, then
/// the publisher announce.
pub struct ProjectsService {
    projects: Arc<dyn ProjectRepository>,
    events: Arc<dyn EventPublisher>,
}

impl ProjectsService {
    pub fn new(projects: Arc<dyn ProjectRepository>, events: Arc<dyn EventPublisher>) -> Self {
        Self { projects, events }
    }

    pub async fn create(
        &self,
        actor: &Actor,
        name: &str,
        description: Option<String>,
    ) -> Result<Project, ServiceError> {
        actor.authorize(Permission::ManageProjects)?;

        let project = Project::create(actor.organization_id, name, description, actor.user_id)?;

        if self.projects.name_taken(actor.organization_id, project.name()).await? {
            return Err(ProjectError::NameTaken(project.name().to_owned()).into());
        }

        Ok(self.projects.create(&project).await?)
    }

    pub async fn find_by_id(&self, actor: &Actor, id: Uuid) -> Result<Project, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        Ok(self
            .projects
            .find_by_id(actor.organization_id, id)
            .await?
            .ok_or(ProjectError::NotFound(id))?)
    }

    pub async fn find_many(
        &self,
        actor: &Actor,
        criteria: FindProjectsCriteria,
    ) -> Result<Page<Project>, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        let criteria = FindProjectsCriteria {
            organization_id: actor.organization_id,
            ..criteria
        };

        Ok(self.projects.find_many(&criteria).await?)
    }

    pub async fn change_status(&self, actor: &Actor, id: Uuid, status: ProjectStatus) -> Result<Project, ServiceError> {
        actor.authorize(Permission::ManageProjects)?;

        let mut project = self.find_by_id(actor, id).await?;

        if project.status() == status {
            return Ok(project);
        }

        project.move_to(status)?;

        let project = self.projects.save(&project).await?;

        if project.is_archived() {
            self.events
                .publish(
                    ProjectTopic::Archived.as_str(),
                    json!({
                        "projectId": project.id().to_string(),
                        "name": project.name(),
                        "organizationId": actor.organization_id.to_string(),
                    }),
                )
                .await?;
        }

        Ok(project)
    }

    pub async fn remove(&self, actor: &Actor, id: Uuid) -> Result<(), ServiceError> {
        actor.authorize(Permission::ManageProjects)?;

        let project = self.find_by_id(actor, id).await?;

        Ok(self.projects.soft_delete(actor.organization_id, project.id()).await?)
    }
}

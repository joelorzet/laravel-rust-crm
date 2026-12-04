use async_trait::async_trait;
use uuid::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::page::Page;
use crate::modules::projects::application::repositories::find_projects_criteria::FindProjectsCriteria;
use crate::modules::projects::domain::project::Project;

/// Where projects are kept. The service only knows this trait; infrastructure decides what fulfils it.
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Project>, Failure>;
    async fn name_taken(&self, organization_id: Uuid, name: &str) -> Result<bool, Failure>;
    async fn find_many(&self, criteria: &FindProjectsCriteria) -> Result<Page<Project>, Failure>;
    async fn create(&self, project: &Project) -> Result<Project, Failure>;
    async fn save(&self, project: &Project) -> Result<Project, Failure>;
    async fn soft_delete(&self, organization_id: Uuid, id: Uuid) -> Result<(), Failure>;
}

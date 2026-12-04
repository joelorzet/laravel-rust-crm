use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::Value;
use uuid::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::actor::Actor;
use crate::common::domain::errors::domain_error::ErrorKind;
use crate::common::domain::page::Page;
use crate::common::domain::role::Role;
use crate::modules::events::application::repositories::event_publisher_repository::EventPublisher;
use crate::modules::projects::application::repositories::find_projects_criteria::FindProjectsCriteria;
use crate::modules::projects::application::repositories::project_repository::ProjectRepository;
use crate::modules::projects::application::services::projects_service::ProjectsService;
use crate::modules::projects::domain::errors::project_error::ProjectError;
use crate::modules::projects::domain::project::Project;
use crate::modules::projects::domain::project_status::ProjectStatus;

const ACME: Uuid = Uuid::from_u128(1);
const GLOBEX: Uuid = Uuid::from_u128(2);

fn actor(organization_id: Uuid, role: Role) -> Actor {
    Actor {
        user_id: 1,
        organization_id,
        role,
    }
}

#[derive(Default)]
struct InMemoryProjects(Mutex<Vec<Project>>);

#[async_trait]
impl ProjectRepository for InMemoryProjects {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Project>, Failure> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.id() == id && p.organization_id() == organization_id)
            .cloned())
    }

    async fn name_taken(&self, organization_id: Uuid, name: &str) -> Result<bool, Failure> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|p| p.organization_id() == organization_id && p.name() == name))
    }

    async fn find_many(&self, criteria: &FindProjectsCriteria) -> Result<Page<Project>, Failure> {
        let items: Vec<_> = self
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.organization_id() == criteria.organization_id)
            .cloned()
            .collect();

        Ok(Page {
            total: items.len() as u64,
            items,
        })
    }

    async fn create(&self, project: &Project) -> Result<Project, Failure> {
        self.0.lock().unwrap().push(project.clone());

        Ok(project.clone())
    }

    async fn save(&self, project: &Project) -> Result<Project, Failure> {
        let mut projects = self.0.lock().unwrap();
        let stored = projects.iter_mut().find(|p| p.id() == project.id()).unwrap();
        *stored = project.clone();

        Ok(project.clone())
    }

    async fn soft_delete(&self, _organization_id: Uuid, id: Uuid) -> Result<(), Failure> {
        self.0.lock().unwrap().retain(|p| p.id() != id);

        Ok(())
    }
}

#[derive(Default)]
struct RecordedEvents(Mutex<Vec<String>>);

#[async_trait]
impl EventPublisher for RecordedEvents {
    async fn publish(&self, topic: &str, _payload: Value) -> Result<(), Failure> {
        self.0.lock().unwrap().push(topic.to_owned());

        Ok(())
    }
}

fn service() -> (ProjectsService, Arc<RecordedEvents>) {
    let events = Arc::new(RecordedEvents::default());

    (
        ProjectsService::new(Arc::new(InMemoryProjects::default()), events.clone()),
        events,
    )
}

#[tokio::test]
async fn a_name_is_unique_inside_an_organization_only() {
    let (projects, _) = service();
    let member = actor(ACME, Role::Member);

    projects.create(&member, "Apollo", None).await.unwrap();
    let error = projects.create(&member, " Apollo ", None).await.unwrap_err();

    assert_eq!(
        error.rejection::<ProjectError>(),
        Some(&ProjectError::NameTaken("Apollo".into()))
    );
    assert!(
        projects
            .create(&actor(GLOBEX, Role::Member), "Apollo", None)
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn archiving_a_project_announces_it() {
    let (projects, events) = service();
    let member = actor(ACME, Role::Member);
    let apollo = projects.create(&member, "Apollo", None).await.unwrap();

    projects
        .change_status(&member, apollo.id(), ProjectStatus::Active)
        .await
        .unwrap();
    assert!(events.0.lock().unwrap().is_empty());

    projects
        .change_status(&member, apollo.id(), ProjectStatus::Archived)
        .await
        .unwrap();
    assert_eq!(*events.0.lock().unwrap(), ["project.archived"]);
}

#[tokio::test]
async fn a_viewer_reads_but_cannot_change_projects() {
    let (projects, _) = service();
    let apollo = projects
        .create(&actor(ACME, Role::Member), "Apollo", None)
        .await
        .unwrap();
    let viewer = actor(ACME, Role::Viewer);

    assert!(projects.find_by_id(&viewer, apollo.id()).await.is_ok());

    let created = projects.create(&viewer, "Gemini", None).await.map(|_| ());
    let changed = projects
        .change_status(&viewer, apollo.id(), ProjectStatus::Active)
        .await
        .map(|_| ());
    let removed = projects.remove(&viewer, apollo.id()).await;

    for result in [created, changed, removed] {
        assert_eq!(result.unwrap_err().kind(), Some(ErrorKind::Forbidden));
    }
}

#[tokio::test]
async fn another_organization_cannot_see_a_project() {
    let (projects, _) = service();
    let apollo = projects
        .create(&actor(ACME, Role::Owner), "Apollo", None)
        .await
        .unwrap();

    let error = projects
        .find_by_id(&actor(GLOBEX, Role::Owner), apollo.id())
        .await
        .unwrap_err();

    assert_eq!(error.kind(), Some(ErrorKind::NotFound));
}

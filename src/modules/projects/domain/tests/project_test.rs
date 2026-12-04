use uuid::Uuid;

use crate::modules::projects::domain::errors::project_error::ProjectError;
use crate::modules::projects::domain::project::Project;
use crate::modules::projects::domain::project_status::ProjectStatus;

const CREATOR: u64 = 1;

fn project() -> Project {
    Project::create(Uuid::nil(), "Apollo", None, CREATOR).unwrap()
}

#[test]
fn a_new_project_starts_as_a_draft_with_a_trimmed_name() {
    let project = Project::create(Uuid::nil(), "  Apollo  ", Some("Moon".into()), CREATOR).unwrap();

    assert_eq!(project.name(), "Apollo");
    assert_eq!(project.description(), Some("Moon"));
    assert_eq!(project.status(), ProjectStatus::Draft);
    assert_eq!(project.state().created_by, Some(CREATOR));
}

#[test]
fn a_blank_description_is_no_description() {
    let project = Project::create(Uuid::nil(), "Apollo", Some("   ".into()), CREATOR).unwrap();

    assert_eq!(project.description(), None);
}

#[test]
fn a_project_needs_a_name() {
    assert_eq!(
        Project::create(Uuid::nil(), "   ", None, CREATOR),
        Err(ProjectError::NameRequired)
    );
}

#[test]
fn a_project_follows_its_lifecycle() {
    let mut project = project();

    project.move_to(ProjectStatus::Active).unwrap();
    project.move_to(ProjectStatus::Archived).unwrap();
    assert!(project.is_archived());

    project.move_to(ProjectStatus::Active).unwrap();
    assert_eq!(project.status(), ProjectStatus::Active);
}

#[test]
fn a_draft_cannot_be_archived() {
    let mut project = project();

    assert_eq!(
        project.move_to(ProjectStatus::Archived),
        Err(ProjectError::Transition {
            from: ProjectStatus::Draft,
            to: ProjectStatus::Archived,
        }),
    );
    assert_eq!(project.status(), ProjectStatus::Draft);
}

#[test]
fn moving_to_the_current_status_changes_nothing() {
    let mut project = project();

    assert_eq!(project.move_to(ProjectStatus::Draft), Ok(()));
}

#[test]
fn statuses_round_trip_through_text() {
    for status in ProjectStatus::ALL {
        assert_eq!(status.as_str().parse::<ProjectStatus>().unwrap(), status);
    }

    assert_eq!(
        "deleted".parse::<ProjectStatus>(),
        Err(ProjectError::UnknownStatus("deleted".into()))
    );
}

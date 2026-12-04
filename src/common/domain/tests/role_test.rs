use uuid::Uuid;

use crate::common::domain::actor::Actor;
use crate::common::domain::errors::access_error::AccessError;
use crate::common::domain::permission::Permission;
use crate::common::domain::role::Role;

fn actor(role: Role) -> Actor {
    Actor {
        user_id: 1,
        organization_id: Uuid::nil(),
        role,
    }
}

#[test]
fn every_role_can_view_the_workspace() {
    for role in Role::ALL {
        assert!(role.can(Permission::ViewWorkspace), "{role} should view");
    }
}

#[test]
fn viewers_only_view() {
    for permission in Permission::ALL.into_iter().skip(1) {
        assert_eq!(
            actor(Role::Viewer).authorize(permission),
            Err(AccessError::Denied(permission))
        );
    }
}

#[test]
fn members_work_but_do_not_administer() {
    let member = actor(Role::Member);

    assert!(member.authorize(Permission::ManageOrders).is_ok());
    assert!(member.authorize(Permission::ManageCustomers).is_ok());
    assert!(member.authorize(Permission::ManageProducts).is_err());
    assert!(member.authorize(Permission::ManageMembers).is_err());
}

#[test]
fn admins_and_owners_can_do_everything() {
    for role in [Role::Admin, Role::Owner] {
        for permission in Permission::ALL {
            assert!(actor(role).authorize(permission).is_ok());
        }
    }
}

#[test]
fn roles_rank_from_viewer_to_owner() {
    assert!(Role::Owner.has_at_least(Role::Admin));
    assert!(Role::Admin.has_at_least(Role::Member));
    assert!(!Role::Member.has_at_least(Role::Admin));
    assert!("auditor".parse::<Role>().is_err());
}

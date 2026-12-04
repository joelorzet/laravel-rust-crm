use crate::common::domain::role::Role;
use crate::modules::organizations::domain::errors::organization_error::OrganizationError;
use crate::modules::organizations::domain::rules::membership_rule::ensure_can_manage;

#[test]
fn admins_manage_members_and_viewers_only() {
    assert!(ensure_can_manage(Role::Admin, Role::Member).is_ok());
    assert!(ensure_can_manage(Role::Admin, Role::Viewer).is_ok());
    assert_eq!(
        ensure_can_manage(Role::Admin, Role::Admin),
        Err(OrganizationError::OwnerRequired("admin".into()))
    );
}

#[test]
fn owners_manage_every_role() {
    for role in Role::ALL {
        assert!(ensure_can_manage(Role::Owner, role).is_ok());
    }
}

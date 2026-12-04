use crate::common::domain::permission::Permission::{self, *};
use crate::common::domain::role::Role;

/// What each role may do. The one place to read or change who can do what.
pub fn permissions_of(role: Role) -> &'static [Permission] {
    match role {
        Role::Owner | Role::Admin => &[
            ViewWorkspace,
            ManageCustomers,
            ManageProjects,
            ManageOrders,
            ManageProducts,
            ManageMembers,
        ],
        Role::Member => &[ViewWorkspace, ManageCustomers, ManageProjects, ManageOrders],
        Role::Viewer => &[ViewWorkspace],
    }
}

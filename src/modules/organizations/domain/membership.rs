use crate::common::domain::role::Role;
use crate::modules::organizations::domain::organization::Organization;

/// An organization as one of its members sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Membership {
    pub organization: Organization,
    pub role: Role,
}

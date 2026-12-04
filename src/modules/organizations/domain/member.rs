use jiff::Timestamp;

use crate::common::domain::role::Role;

/// A person in an organization, with the role they hold there.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub user_id: u64,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub joined_at: Timestamp,
}

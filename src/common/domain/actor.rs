use uuid::Uuid;

use crate::common::domain::errors::access_error::AccessError;
use crate::common::domain::permission::Permission;
use crate::common::domain::role::Role;

/// Who is acting, inside which organization, with which role. Every service call carries one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Actor {
    pub user_id: u64,
    pub organization_id: Uuid,
    pub role: Role,
}

impl Actor {
    pub fn authorize(&self, permission: Permission) -> Result<(), AccessError> {
        if !self.role.can(permission) {
            return Err(AccessError::Denied(permission));
        }

        Ok(())
    }
}

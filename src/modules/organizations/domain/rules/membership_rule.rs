use crate::common::domain::role::Role;
use crate::modules::organizations::domain::errors::organization_error::OrganizationError;

/// Admins manage members and viewers; only an owner grants, changes or takes away admin and owner.
pub fn ensure_can_manage(actor_role: Role, role: Role) -> Result<(), OrganizationError> {
    if role.has_at_least(Role::Admin) && actor_role != Role::Owner {
        return Err(OrganizationError::OwnerRequired(role.to_string()));
    }

    Ok(())
}

use laravel::model::join_row;
use laravel::time::Timestamp;

/// The `organization_members` join row: what links a user to an organization, and as what.
#[join_row(table = "organization_members")]
pub struct OrganizationMemberEntity {
    pub role: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

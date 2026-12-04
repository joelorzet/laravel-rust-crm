use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct OrganizationResponseDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub role: &'static str,
    /// What the role allows here, so a page can hide what the server would refuse.
    pub permissions: Vec<&'static str>,
}

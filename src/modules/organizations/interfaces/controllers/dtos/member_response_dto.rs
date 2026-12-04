use jiff::Timestamp;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberResponseDto {
    pub user_id: u64,
    pub name: String,
    pub email: String,
    pub role: &'static str,
    pub joined_at: Timestamp,
    pub is_you: bool,
}

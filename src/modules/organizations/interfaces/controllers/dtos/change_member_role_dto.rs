#[laravel::input]
#[validate(authenticated)]
pub struct ChangeMemberRoleDto {
    #[validate(required)]
    pub role: String,
}

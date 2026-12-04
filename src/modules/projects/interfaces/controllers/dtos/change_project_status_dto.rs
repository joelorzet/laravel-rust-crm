#[laravel::input]
#[validate(authenticated)]
pub struct ChangeProjectStatusDto {
    #[validate(required)]
    pub status: String,
}

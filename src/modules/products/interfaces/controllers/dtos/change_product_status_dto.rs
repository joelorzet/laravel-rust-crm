#[laravel::input]
#[validate(authenticated)]
pub struct ChangeProductStatusDto {
    #[validate(required)]
    pub status: String,
}

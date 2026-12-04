#[laravel::input]
#[validate(authenticated)]
pub struct ChangeOrderStatusDto {
    #[validate(required)]
    pub status: String,
}

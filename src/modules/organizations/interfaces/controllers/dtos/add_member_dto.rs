#[laravel::input]
#[validate(authenticated)]
pub struct AddMemberDto {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub role: String,
}

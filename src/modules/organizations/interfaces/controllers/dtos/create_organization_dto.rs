#[laravel::input]
#[validate(authenticated)]
pub struct CreateOrganizationDto {
    #[validate(required, max_length(120))]
    pub name: String,
}

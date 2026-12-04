#[laravel::input]
#[validate(authenticated)]
pub struct CreateProjectDto {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
}

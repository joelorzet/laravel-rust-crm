#[laravel::query]
pub struct ListCustomersQueryDto {
    #[default]
    #[validate(max_length(100))]
    pub search: String,
    pub status: Option<String>,
    pub sort: Option<String>,
    pub direction: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

use crate::modules::customers::domain::customer_details::CustomerDetails;

#[laravel::input]
#[validate(authenticated)]
pub struct SaveCustomerDto {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    #[validate(max_length(255))]
    pub company: Option<String>,
    #[validate(max_length(5000))]
    pub notes: Option<String>,
    #[validate(required)]
    pub status: String,
}

impl SaveCustomerDto {
    pub fn details(&self) -> CustomerDetails {
        CustomerDetails {
            name: self.name.clone(),
            email: self.email.clone(),
            phone: self.phone.clone(),
            company: self.company.clone(),
            notes: self.notes.clone(),
        }
    }
}

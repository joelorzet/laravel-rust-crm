use crate::common::application::errors::service_error::Failure;
use crate::modules::customers::domain::customer::Customer;
use crate::modules::customers::domain::customer_details::CustomerDetails;
use crate::modules::customers::infrastructure::database::entities::customer_entity::CustomerEntity;
use crate::modules::customers::interfaces::controllers::dtos::customer_response_dto::CustomerResponseDto;

pub struct CustomerMapper;

impl CustomerMapper {
    pub fn to_customer(entity: CustomerEntity) -> Result<Customer, Failure> {
        Ok(Customer::from_state(
            entity.id,
            entity.organization_id,
            CustomerDetails {
                name: entity.name,
                email: entity.email,
                phone: entity.phone,
                company: entity.company,
                notes: entity.notes,
            },
            entity.status.parse()?,
            entity.created_at,
        ))
    }

    pub fn to_response_dto(customer: &Customer) -> CustomerResponseDto {
        let details = customer.details();

        CustomerResponseDto {
            id: customer.id(),
            name: details.name.clone(),
            email: details.email.clone(),
            phone: details.phone.clone(),
            company: details.company.clone(),
            notes: details.notes.clone(),
            status: customer.status().as_str(),
            created_at: customer.created_at(),
        }
    }
}

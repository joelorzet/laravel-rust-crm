use uuid::Uuid;

use crate::modules::customers::domain::customer::Customer;
use crate::modules::customers::domain::customer_details::CustomerDetails;
use crate::modules::customers::domain::customer_status::CustomerStatus;
use crate::modules::customers::domain::errors::customer_error::CustomerError;

fn details(name: &str, email: Option<&str>) -> CustomerDetails {
    CustomerDetails {
        name: name.into(),
        email: email.map(Into::into),
        ..Default::default()
    }
}

#[test]
fn details_are_trimmed_and_blank_fields_dropped() {
    let customer = Customer::create(
        Uuid::nil(),
        CustomerDetails {
            name: "  Ada Lovelace ".into(),
            email: Some(" ADA@Example.com ".into()),
            phone: Some("   ".into()),
            ..Default::default()
        },
        CustomerStatus::Lead,
    )
    .unwrap();

    assert_eq!(customer.details().name, "Ada Lovelace");
    assert_eq!(customer.details().email.as_deref(), Some("ada@example.com"));
    assert_eq!(customer.details().phone, None);
}

#[test]
fn a_customer_needs_a_name_and_a_real_email() {
    assert_eq!(
        Customer::create(Uuid::nil(), details(" ", None), CustomerStatus::Lead),
        Err(CustomerError::NameRequired)
    );
    assert_eq!(
        Customer::create(Uuid::nil(), details("Ada", Some("ada")), CustomerStatus::Lead),
        Err(CustomerError::InvalidEmail("ada".into()))
    );
}

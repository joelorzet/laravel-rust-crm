use uuid::Uuid;

use crate::modules::customers::domain::customer_status::CustomerStatus;

use crate::common::application::repositories::sort::Sort;

crate::sort_fields!(CustomerSortField {
    Name => "name",
    Company => "company",
    Status => "status",
    CreatedAt => "created_at",
});

#[derive(Clone, Debug, PartialEq)]
pub struct FindCustomersCriteria {
    pub organization_id: Uuid,
    pub page: u32,
    pub limit: u32,
    pub search: Option<String>,
    pub status: Option<CustomerStatus>,
    pub sort: Sort<CustomerSortField>,
}

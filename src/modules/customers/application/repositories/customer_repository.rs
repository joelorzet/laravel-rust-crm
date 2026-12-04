use async_trait::async_trait;
use uuid::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::page::Page;
use crate::modules::customers::application::repositories::find_customers_criteria::FindCustomersCriteria;
use crate::modules::customers::domain::customer::Customer;

#[async_trait]
pub trait CustomerRepository: Send + Sync {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Customer>, Failure>;
    async fn find_many(&self, criteria: &FindCustomersCriteria) -> Result<Page<Customer>, Failure>;
    async fn find_all(&self, organization_id: Uuid) -> Result<Vec<Customer>, Failure>;
    async fn create(&self, customer: &Customer) -> Result<Customer, Failure>;
    async fn save(&self, customer: &Customer) -> Result<Customer, Failure>;
    async fn soft_delete(&self, organization_id: Uuid, id: Uuid) -> Result<(), Failure>;
}

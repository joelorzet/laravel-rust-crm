use std::sync::Arc;

use uuid::Uuid;

use crate::common::application::errors::service_error::ServiceError;
use crate::common::domain::actor::Actor;
use crate::common::domain::page::Page;
use crate::common::domain::permission::Permission;
use crate::modules::customers::application::repositories::customer_repository::CustomerRepository;
use crate::modules::customers::application::repositories::find_customers_criteria::FindCustomersCriteria;
use crate::modules::customers::domain::customer::Customer;
use crate::modules::customers::domain::customer_details::CustomerDetails;
use crate::modules::customers::domain::customer_status::CustomerStatus;
use crate::modules::customers::domain::errors::customer_error::CustomerError;

pub struct CustomersService {
    customers: Arc<dyn CustomerRepository>,
}

impl CustomersService {
    pub fn new(customers: Arc<dyn CustomerRepository>) -> Self {
        Self { customers }
    }

    pub async fn find_many(
        &self,
        actor: &Actor,
        criteria: FindCustomersCriteria,
    ) -> Result<Page<Customer>, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        let criteria = FindCustomersCriteria {
            organization_id: actor.organization_id,
            ..criteria
        };

        Ok(self.customers.find_many(&criteria).await?)
    }

    /// Every customer, for choosing one on a form.
    pub async fn find_all(&self, actor: &Actor) -> Result<Vec<Customer>, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        Ok(self.customers.find_all(actor.organization_id).await?)
    }

    pub async fn find_by_id(&self, actor: &Actor, id: Uuid) -> Result<Customer, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        Ok(self
            .customers
            .find_by_id(actor.organization_id, id)
            .await?
            .ok_or(CustomerError::NotFound(id))?)
    }

    pub async fn create(
        &self,
        actor: &Actor,
        details: CustomerDetails,
        status: CustomerStatus,
    ) -> Result<Customer, ServiceError> {
        actor.authorize(Permission::ManageCustomers)?;

        let customer = Customer::create(actor.organization_id, details, status)?;

        Ok(self.customers.create(&customer).await?)
    }

    pub async fn update(
        &self,
        actor: &Actor,
        id: Uuid,
        details: CustomerDetails,
        status: CustomerStatus,
    ) -> Result<Customer, ServiceError> {
        actor.authorize(Permission::ManageCustomers)?;

        let mut customer = self.find_by_id(actor, id).await?;
        customer.update(details, status)?;

        Ok(self.customers.save(&customer).await?)
    }

    pub async fn remove(&self, actor: &Actor, id: Uuid) -> Result<(), ServiceError> {
        actor.authorize(Permission::ManageCustomers)?;

        let customer = self.find_by_id(actor, id).await?;

        Ok(self.customers.soft_delete(actor.organization_id, customer.id()).await?)
    }
}

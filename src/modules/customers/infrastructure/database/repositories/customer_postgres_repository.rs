use async_trait::async_trait;
use laravel::container::singleton;
use laravel::model::{create, update};
use laravel::str::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::page::Page;
use crate::common::infrastructure::database::ordering::ordered;
use crate::modules::customers::application::mappers::customer_mapper::CustomerMapper;
use crate::modules::customers::application::repositories::customer_repository::CustomerRepository;
use crate::modules::customers::application::repositories::find_customers_criteria::{
    CustomerSortField, FindCustomersCriteria,
};
use crate::modules::customers::domain::customer::Customer;
use crate::modules::customers::infrastructure::database::entities::customer_entity::CustomerEntity;

pub struct CustomerPostgresRepository;

#[singleton(as = dyn CustomerRepository)]
async fn customer_postgres_repository() -> laravel::Result<CustomerPostgresRepository> {
    Ok(CustomerPostgresRepository)
}

#[async_trait]
impl CustomerRepository for CustomerPostgresRepository {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Customer>, Failure> {
        let entity = CustomerEntity::query()
            .filter(CustomerEntity::organization_id.eq(organization_id))
            .filter(CustomerEntity::id.eq(id) & CustomerEntity::deleted_at.is_null())
            .first()
            .await?;

        entity.map(CustomerMapper::to_customer).transpose()
    }

    async fn find_many(&self, criteria: &FindCustomersCriteria) -> Result<Page<Customer>, Failure> {
        let query = CustomerEntity::query()
            .filter(CustomerEntity::organization_id.eq(criteria.organization_id))
            .filter(CustomerEntity::deleted_at.is_null())
            .when_some(criteria.status, |query, status| {
                query.filter(CustomerEntity::status.eq(status.as_str()))
            })
            .when_some(criteria.search.as_deref(), |query, search| {
                query.filter(
                    CustomerEntity::name.contains(search)
                        | CustomerEntity::email.contains(search)
                        | CustomerEntity::company.contains(search),
                )
            });

        let total = query.clone().count().await?;
        let entities = query
            .order_by(match criteria.sort.field {
                CustomerSortField::Name => ordered(CustomerEntity::name, criteria.sort.direction),
                CustomerSortField::Company => ordered(CustomerEntity::company, criteria.sort.direction),
                CustomerSortField::Status => ordered(CustomerEntity::status, criteria.sort.direction),
                CustomerSortField::CreatedAt => ordered(CustomerEntity::created_at, criteria.sort.direction),
            })
            .order_by(CustomerEntity::id.asc())
            .for_page(criteria.page.into(), criteria.limit.into())
            .get()
            .await?;

        Ok(Page {
            items: entities
                .into_iter()
                .map(CustomerMapper::to_customer)
                .collect::<Result<_, _>>()?,
            total: total as u64,
        })
    }

    async fn find_all(&self, organization_id: Uuid) -> Result<Vec<Customer>, Failure> {
        CustomerEntity::query()
            .filter(CustomerEntity::organization_id.eq(organization_id))
            .filter(CustomerEntity::deleted_at.is_null())
            .order_by(CustomerEntity::name.asc())
            .get()
            .await?
            .into_iter()
            .map(CustomerMapper::to_customer)
            .collect()
    }

    async fn create(&self, customer: &Customer) -> Result<Customer, Failure> {
        let details = customer.details();
        let entity = create!(CustomerEntity {
            id: customer.id(),
            organization_id: customer.organization_id(),
            name: &details.name,
            email: details.email.clone(),
            phone: details.phone.clone(),
            company: details.company.clone(),
            notes: details.notes.clone(),
            status: customer.status().as_str(),
            created_at: customer.created_at(),
        })
        .await?;

        CustomerMapper::to_customer(entity)
    }

    async fn save(&self, customer: &Customer) -> Result<Customer, Failure> {
        let details = customer.details();
        let mut entity = CustomerEntity::find(customer.id())
            .await?
            .ok_or("the customer row is missing")?;

        update!(entity {
            name: &details.name,
            email: details.email.clone(),
            phone: details.phone.clone(),
            company: details.company.clone(),
            notes: details.notes.clone(),
            status: customer.status().as_str(),
        })
        .await?;

        CustomerMapper::to_customer(entity)
    }

    async fn soft_delete(&self, organization_id: Uuid, id: Uuid) -> Result<(), Failure> {
        update!(CustomerEntity::query()
            .filter(CustomerEntity::organization_id.eq(organization_id))
            .filter(CustomerEntity::id.eq(id)) {
            deleted_at: laravel::now(),
        })
        .await?;

        Ok(())
    }
}

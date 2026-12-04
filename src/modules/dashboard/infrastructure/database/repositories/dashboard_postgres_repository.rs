use async_trait::async_trait;
use laravel::container::singleton;
use laravel::str::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::modules::customers::domain::customer_status::CustomerStatus;
use crate::modules::customers::infrastructure::database::entities::customer_entity::CustomerEntity;
use crate::modules::dashboard::application::repositories::dashboard_repository::DashboardRepository;
use crate::modules::dashboard::domain::dashboard_stats::DashboardStats;
use crate::modules::orders::domain::order_status::OrderStatus;
use crate::modules::orders::infrastructure::database::entities::order_entity::OrderEntity;
use crate::modules::organizations::infrastructure::database::entities::organization_entity::OrganizationEntity;
use crate::modules::products::domain::product_status::ProductStatus;
use crate::modules::products::infrastructure::database::entities::product_entity::ProductEntity;
use crate::modules::projects::domain::project_status::ProjectStatus;
use crate::modules::projects::infrastructure::database::entities::project_entity::ProjectEntity;

pub struct DashboardPostgresRepository;

#[singleton(as = dyn DashboardRepository)]
async fn dashboard_postgres_repository() -> laravel::Result<DashboardPostgresRepository> {
    Ok(DashboardPostgresRepository)
}

#[async_trait]
impl DashboardRepository for DashboardPostgresRepository {
    async fn stats(&self, organization_id: Uuid) -> Result<DashboardStats, Failure> {
        let organization = OrganizationEntity::find(organization_id)
            .await?
            .ok_or("the organization row is missing")?;

        let revenue_statuses = OrderStatus::ALL
            .into_iter()
            .filter(|status| status.is_revenue())
            .map(OrderStatus::as_str);
        let open_statuses = [OrderStatus::Placed.as_str(), OrderStatus::Paid.as_str()];
        let month_start = laravel::now().first_of_month()?.start_of_day()?.timestamp();

        let customers = || organization.customers().filter(CustomerEntity::deleted_at.is_null());
        let revenue = || {
            organization
                .orders()
                .filter(OrderEntity::status.is_in(revenue_statuses.clone()))
        };

        Ok(DashboardStats {
            customers: customers().count().await? as u64,
            leads: customers()
                .filter(CustomerEntity::status.eq(CustomerStatus::Lead.as_str()))
                .count()
                .await? as u64,
            open_orders: organization
                .orders()
                .filter(OrderEntity::status.is_in(open_statuses))
                .count()
                .await? as u64,
            revenue_this_month_cents: revenue()
                .filter(OrderEntity::created_at.ge(month_start))
                .sum(OrderEntity::total_cents)
                .await?
                .unwrap_or_default(),
            revenue_total_cents: revenue().sum(OrderEntity::total_cents).await?.unwrap_or_default(),
            active_projects: organization
                .projects()
                .filter(ProjectEntity::deleted_at.is_null())
                .filter(ProjectEntity::status.eq(ProjectStatus::Active.as_str()))
                .count()
                .await? as u64,
            active_products: organization
                .products()
                .filter(ProductEntity::status.eq(ProductStatus::Active.as_str()))
                .count()
                .await? as u64,
        })
    }
}

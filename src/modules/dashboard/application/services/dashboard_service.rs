use std::sync::Arc;

use crate::common::application::errors::service_error::ServiceError;
use crate::common::application::repositories::sort::{Sort, SortDirection};
use crate::common::domain::actor::Actor;
use crate::common::domain::permission::Permission;
use crate::modules::dashboard::application::repositories::dashboard_repository::DashboardRepository;
use crate::modules::dashboard::domain::dashboard_stats::DashboardStats;
use crate::modules::orders::application::repositories::find_orders_criteria::{FindOrdersCriteria, OrderSortField};
use crate::modules::orders::application::repositories::order_repository::OrderRepository;
use crate::modules::orders::domain::order::Order;

const RECENT_ORDERS: u32 = 5;

pub struct DashboardService {
    dashboard: Arc<dyn DashboardRepository>,
    orders: Arc<dyn OrderRepository>,
}

impl DashboardService {
    pub fn new(dashboard: Arc<dyn DashboardRepository>, orders: Arc<dyn OrderRepository>) -> Self {
        Self { dashboard, orders }
    }

    pub async fn overview(&self, actor: &Actor) -> Result<(DashboardStats, Vec<Order>), ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        let stats = self.dashboard.stats(actor.organization_id).await?;
        let recent = self
            .orders
            .find_many(&FindOrdersCriteria {
                organization_id: actor.organization_id,
                page: 1,
                limit: RECENT_ORDERS,
                status: None,
                customer_id: None,
                sort: Sort::new(OrderSortField::Number, SortDirection::Desc),
            })
            .await?;

        Ok((stats, recent.items))
    }
}

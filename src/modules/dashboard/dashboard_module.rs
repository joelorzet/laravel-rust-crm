use laravel::auth::Authenticate;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::modules::dashboard::application::repositories::dashboard_repository::DashboardRepository;
use crate::modules::dashboard::application::services::dashboard_service::DashboardService;
use crate::modules::dashboard::interfaces::controllers::dashboard_controller;
use crate::modules::orders::application::repositories::order_repository::OrderRepository;

#[singleton]
async fn dashboard_service(
    dashboard: Inject<dyn DashboardRepository>,
    orders: Inject<dyn OrderRepository>,
) -> laravel::Result<DashboardService> {
    Ok(DashboardService::new(dashboard.into(), orders.into()))
}

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/orgs/{organization}", dashboard_controller::show);
    });
}

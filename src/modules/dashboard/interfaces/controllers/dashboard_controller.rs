use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde_json::json;

use crate::common::interfaces::filters::domain_error_filter::rejection;
use crate::modules::dashboard::application::services::dashboard_service::DashboardService;
use crate::modules::orders::application::mappers::order_mapper::OrderMapper;
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;

pub async fn show(current: CurrentMember, dashboard: Inject<DashboardService>) -> laravel::Result<inertia::Page> {
    let (stats, recent_orders) = dashboard.overview(&current.actor).await.map_err(rejection)?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats => json!({
                "customers": stats.customers,
                "leads": stats.leads,
                "openOrders": stats.open_orders,
                "revenueThisMonthCents": stats.revenue_this_month_cents,
                "revenueTotalCents": stats.revenue_total_cents,
                "activeProjects": stats.active_projects,
                "activeProducts": stats.active_products,
            }),
            recentOrders => recent_orders.iter().map(OrderMapper::to_response_dto).collect::<Vec<_>>(),
        },
    ))
}

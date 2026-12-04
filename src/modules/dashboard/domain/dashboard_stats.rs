#[derive(Clone, Debug, Default, PartialEq)]
pub struct DashboardStats {
    pub customers: u64,
    pub leads: u64,
    pub open_orders: u64,
    pub revenue_this_month_cents: i64,
    pub revenue_total_cents: i64,
    pub active_projects: u64,
    pub active_products: u64,
}

use uuid::Uuid;

use crate::modules::orders::domain::order_status::OrderStatus;

use crate::common::application::repositories::sort::Sort;

crate::sort_fields!(OrderSortField {
    Number => "number",
    Status => "status",
    Total => "total",
    CreatedAt => "created_at",
});

#[derive(Clone, Debug, PartialEq)]
pub struct FindOrdersCriteria {
    pub organization_id: Uuid,
    pub page: u32,
    pub limit: u32,
    pub status: Option<OrderStatus>,
    pub customer_id: Option<Uuid>,
    pub sort: Sort<OrderSortField>,
}

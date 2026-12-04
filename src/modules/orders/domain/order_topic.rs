use crate::modules::orders::domain::order_status::OrderStatus;

/// The topic announced when an order reaches `status`, if that move is worth announcing.
pub fn topic_for(status: OrderStatus) -> Option<&'static str> {
    match status {
        OrderStatus::Placed => Some("order.placed"),
        OrderStatus::Paid => Some("order.paid"),
        OrderStatus::Fulfilled => Some("order.fulfilled"),
        OrderStatus::Cancelled => Some("order.cancelled"),
        OrderStatus::Draft => None,
    }
}

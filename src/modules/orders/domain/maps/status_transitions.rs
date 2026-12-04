use crate::modules::orders::domain::order_status::OrderStatus::{self, *};

/// The statuses an order in `from` may move to. Fulfilled and cancelled orders are final.
pub fn allowed_statuses(from: OrderStatus) -> &'static [OrderStatus] {
    match from {
        Draft => &[Placed, Cancelled],
        Placed => &[Paid, Cancelled],
        Paid => &[Fulfilled],
        Fulfilled | Cancelled => &[],
    }
}

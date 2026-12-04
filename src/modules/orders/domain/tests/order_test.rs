use uuid::Uuid;

use crate::modules::orders::domain::errors::order_error::OrderError;
use crate::modules::orders::domain::order::{Order, OrderCustomer};
use crate::modules::orders::domain::order_item::OrderItem;
use crate::modules::orders::domain::order_status::OrderStatus;

fn item(unit_price_cents: i64, quantity: u32) -> OrderItem {
    OrderItem {
        product_id: Uuid::nil(),
        product_name: "Widget".into(),
        unit_price_cents,
        quantity,
    }
}

fn order(items: Vec<OrderItem>) -> Result<Order, OrderError> {
    let customer = OrderCustomer {
        id: Uuid::nil(),
        name: "Ada".into(),
    };

    Order::create(Uuid::nil(), 1, customer, items, 1)
}

#[test]
fn the_total_adds_up_every_line() {
    let order = order(vec![item(1_500, 2), item(250, 3)]).unwrap();

    assert_eq!(order.total_cents(), 3_750);
    assert_eq!(order.status(), OrderStatus::Draft);
}

#[test]
fn an_order_needs_items_with_a_quantity() {
    assert_eq!(order(vec![]), Err(OrderError::NoItems));
    assert_eq!(order(vec![item(100, 0)]), Err(OrderError::InvalidQuantity));
}

#[test]
fn an_order_is_placed_paid_then_fulfilled() {
    let mut order = order(vec![item(100, 1)]).unwrap();

    for status in [OrderStatus::Placed, OrderStatus::Paid, OrderStatus::Fulfilled] {
        order.move_to(status).unwrap();
    }

    assert!(order.next_statuses().is_empty());
}

#[test]
fn a_paid_order_cannot_be_cancelled_and_a_draft_cannot_be_paid() {
    let mut order = order(vec![item(100, 1)]).unwrap();

    assert_eq!(
        order.move_to(OrderStatus::Paid),
        Err(OrderError::Transition {
            from: OrderStatus::Draft,
            to: OrderStatus::Paid,
        })
    );

    order.move_to(OrderStatus::Placed).unwrap();
    order.move_to(OrderStatus::Paid).unwrap();

    assert!(order.move_to(OrderStatus::Cancelled).is_err());
}

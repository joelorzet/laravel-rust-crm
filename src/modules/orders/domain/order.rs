use jiff::Timestamp;
use uuid::Uuid;

use crate::modules::orders::domain::errors::order_error::OrderError;
use crate::modules::orders::domain::maps::status_transitions::allowed_statuses;
use crate::modules::orders::domain::order_item::OrderItem;
use crate::modules::orders::domain::order_status::OrderStatus;

/// Who an order is for, as the order remembers them.
#[derive(Clone, Debug, PartialEq)]
pub struct OrderCustomer {
    pub id: Uuid,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OrderState {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub number: i64,
    pub customer: OrderCustomer,
    pub status: OrderStatus,
    pub items: Vec<OrderItem>,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    state: OrderState,
}

impl Order {
    pub fn create(
        organization_id: Uuid,
        number: i64,
        customer: OrderCustomer,
        items: Vec<OrderItem>,
        created_by: u64,
    ) -> Result<Self, OrderError> {
        if items.is_empty() {
            return Err(OrderError::NoItems);
        }

        if items.iter().any(|item| item.quantity == 0) {
            return Err(OrderError::InvalidQuantity);
        }

        Ok(Self {
            state: OrderState {
                id: Uuid::now_v7(),
                organization_id,
                number,
                customer,
                status: OrderStatus::Draft,
                items,
                created_by: Some(created_by),
                created_at: Timestamp::now(),
            },
        })
    }

    /// Rehydrates an order that was already valid when it was stored. Only mappers call it.
    pub fn from_state(state: OrderState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &OrderState {
        &self.state
    }

    pub fn id(&self) -> Uuid {
        self.state.id
    }

    pub fn number(&self) -> i64 {
        self.state.number
    }

    pub fn status(&self) -> OrderStatus {
        self.state.status
    }

    pub fn items(&self) -> &[OrderItem] {
        &self.state.items
    }

    pub fn total_cents(&self) -> i64 {
        self.state.items.iter().map(OrderItem::subtotal_cents).sum()
    }

    pub fn next_statuses(&self) -> &'static [OrderStatus] {
        allowed_statuses(self.state.status)
    }

    pub fn move_to(&mut self, status: OrderStatus) -> Result<(), OrderError> {
        let current = self.state.status;

        if current == status {
            return Ok(());
        }

        if !allowed_statuses(current).contains(&status) {
            return Err(OrderError::Transition {
                from: current,
                to: status,
            });
        }

        self.state.status = status;

        Ok(())
    }
}

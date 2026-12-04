use uuid::Uuid;

use crate::common::domain::errors::domain_error::{DomainError, ErrorKind};
use crate::modules::orders::domain::order_status::OrderStatus;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum OrderError {
    #[error("Order {0} was not found")]
    NotFound(Uuid),
    #[error("Choose a customer for the order")]
    CustomerNotFound(Uuid),
    #[error("An order needs at least one item")]
    NoItems,
    #[error("Each item needs a quantity of at least 1")]
    InvalidQuantity,
    #[error("{0} is not available")]
    ProductUnavailable(String),
    #[error("An order cannot move from {from} to {to}")]
    Transition { from: OrderStatus, to: OrderStatus },
    #[error("`{0}` is not an order status")]
    UnknownStatus(String),
}

impl DomainError for OrderError {
    fn kind(&self) -> ErrorKind {
        match self {
            Self::NotFound(_) => ErrorKind::NotFound,
            _ => ErrorKind::Unprocessable,
        }
    }
}

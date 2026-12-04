use uuid::Uuid;

use crate::common::domain::errors::domain_error::{DomainError, ErrorKind};
use crate::modules::products::domain::product_status::ProductStatus;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ProductError {
    #[error("Product {0} was not found")]
    NotFound(Uuid),
    #[error("A product needs a name")]
    NameRequired,
    #[error("A SKU uses letters, digits and dashes only")]
    InvalidSku,
    #[error("Another product already uses SKU {0}")]
    SkuTaken(String),
    #[error("A price cannot be negative")]
    NegativePrice,
    #[error("A product cannot move from {from} to {to}")]
    Transition { from: ProductStatus, to: ProductStatus },
    #[error("`{0}` is not a product status")]
    UnknownStatus(String),
}

impl DomainError for ProductError {
    fn kind(&self) -> ErrorKind {
        match self {
            Self::NotFound(_) => ErrorKind::NotFound,
            Self::SkuTaken(_) => ErrorKind::Conflict,
            Self::NameRequired
            | Self::InvalidSku
            | Self::NegativePrice
            | Self::Transition { .. }
            | Self::UnknownStatus(_) => ErrorKind::Unprocessable,
        }
    }
}

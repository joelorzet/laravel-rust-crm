use jiff::Timestamp;
use uuid::Uuid;

use crate::modules::products::domain::errors::product_error::ProductError;
use crate::modules::products::domain::maps::status_transitions::allowed_statuses;
use crate::modules::products::domain::product_details::ProductDetails;
use crate::modules::products::domain::product_status::ProductStatus;

#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    id: Uuid,
    organization_id: Uuid,
    details: ProductDetails,
    status: ProductStatus,
    created_at: Timestamp,
}

impl Product {
    /// A new product starts as a draft, so it can be prepared before anyone can order it.
    pub fn create(organization_id: Uuid, details: ProductDetails) -> Result<Self, ProductError> {
        Ok(Self {
            id: Uuid::now_v7(),
            organization_id,
            details: details.validated()?,
            status: ProductStatus::Draft,
            created_at: Timestamp::now(),
        })
    }

    /// Rehydrates a product that was already valid when it was stored. Only mappers call it.
    pub fn from_state(
        id: Uuid,
        organization_id: Uuid,
        details: ProductDetails,
        status: ProductStatus,
        created_at: Timestamp,
    ) -> Self {
        Self {
            id,
            organization_id,
            details,
            status,
            created_at,
        }
    }

    pub fn update(&mut self, details: ProductDetails) -> Result<(), ProductError> {
        self.details = details.validated()?;

        Ok(())
    }

    pub fn move_to(&mut self, status: ProductStatus) -> Result<(), ProductError> {
        if self.status == status {
            return Ok(());
        }

        if !allowed_statuses(self.status).contains(&status) {
            return Err(ProductError::Transition {
                from: self.status,
                to: status,
            });
        }

        self.status = status;

        Ok(())
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn organization_id(&self) -> Uuid {
        self.organization_id
    }

    pub fn details(&self) -> &ProductDetails {
        &self.details
    }

    pub fn name(&self) -> &str {
        &self.details.name
    }

    pub fn price_cents(&self) -> i64 {
        self.details.price_cents
    }

    pub fn status(&self) -> ProductStatus {
        self.status
    }

    pub fn next_statuses(&self) -> &'static [ProductStatus] {
        allowed_statuses(self.status)
    }

    /// Only a product on sale can be put on a new order.
    pub fn is_orderable(&self) -> bool {
        self.status == ProductStatus::Active
    }

    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }
}

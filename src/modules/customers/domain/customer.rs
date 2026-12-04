use jiff::Timestamp;
use uuid::Uuid;

use crate::modules::customers::domain::customer_details::CustomerDetails;
use crate::modules::customers::domain::customer_status::CustomerStatus;
use crate::modules::customers::domain::errors::customer_error::CustomerError;

#[derive(Clone, Debug, PartialEq)]
pub struct Customer {
    id: Uuid,
    organization_id: Uuid,
    details: CustomerDetails,
    status: CustomerStatus,
    created_at: Timestamp,
}

impl Customer {
    pub fn create(
        organization_id: Uuid,
        details: CustomerDetails,
        status: CustomerStatus,
    ) -> Result<Self, CustomerError> {
        Ok(Self {
            id: Uuid::now_v7(),
            organization_id,
            details: details.validated()?,
            status,
            created_at: Timestamp::now(),
        })
    }

    /// Rehydrates a customer that was already valid when it was stored. Only mappers call it.
    pub fn from_state(
        id: Uuid,
        organization_id: Uuid,
        details: CustomerDetails,
        status: CustomerStatus,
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

    pub fn update(&mut self, details: CustomerDetails, status: CustomerStatus) -> Result<(), CustomerError> {
        self.details = details.validated()?;
        self.status = status;

        Ok(())
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn organization_id(&self) -> Uuid {
        self.organization_id
    }

    pub fn details(&self) -> &CustomerDetails {
        &self.details
    }

    pub fn status(&self) -> CustomerStatus {
        self.status
    }

    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }
}

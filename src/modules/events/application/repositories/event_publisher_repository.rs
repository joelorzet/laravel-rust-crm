use async_trait::async_trait;
use serde_json::Value;

use crate::common::application::errors::service_error::Failure;

#[async_trait]
pub trait EventPublisher: Send + Sync {
    async fn publish(&self, topic: &str, payload: Value) -> Result<(), Failure>;
}

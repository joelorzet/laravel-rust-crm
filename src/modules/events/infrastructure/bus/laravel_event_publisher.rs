use async_trait::async_trait;
use laravel::container::singleton;
use laravel::event::{Event, listener};
use serde_json::Value;

use crate::common::application::errors::service_error::Failure;
use crate::modules::events::application::repositories::event_publisher_repository::EventPublisher;

/// Carries every topic through Laravel's event bus, so listeners (queued or not) can react.
/// Swap this for a broker publisher when one is needed; no module changes.
#[derive(Clone, Debug, Event)]
pub struct DomainEventPublished {
    pub topic: String,
    pub payload: Value,
}

pub struct LaravelEventPublisher;

#[singleton(as = dyn EventPublisher)]
async fn laravel_event_publisher() -> laravel::Result<LaravelEventPublisher> {
    Ok(LaravelEventPublisher)
}

#[async_trait]
impl EventPublisher for LaravelEventPublisher {
    async fn publish(&self, topic: &str, payload: Value) -> Result<(), Failure> {
        DomainEventPublished {
            topic: topic.to_owned(),
            payload,
        }
        .dispatch()
        .await?;

        Ok(())
    }
}

#[listener]
async fn log_domain_event(event: Event<DomainEventPublished>) {
    tracing::info!(topic = event.topic, payload = %event.payload, "domain event published");
}

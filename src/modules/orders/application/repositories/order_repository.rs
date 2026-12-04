use async_trait::async_trait;
use uuid::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::page::Page;
use crate::modules::orders::application::repositories::find_orders_criteria::FindOrdersCriteria;
use crate::modules::orders::domain::order::Order;

#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Order>, Failure>;
    async fn find_many(&self, criteria: &FindOrdersCriteria) -> Result<Page<Order>, Failure>;
    async fn next_number(&self, organization_id: Uuid) -> Result<i64, Failure>;
    /// Stores the order and its items together.
    async fn create(&self, order: &Order) -> Result<Order, Failure>;
    async fn save_status(&self, order: &Order) -> Result<Order, Failure>;
}

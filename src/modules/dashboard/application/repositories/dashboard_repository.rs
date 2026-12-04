use async_trait::async_trait;
use uuid::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::modules::dashboard::domain::dashboard_stats::DashboardStats;

#[async_trait]
pub trait DashboardRepository: Send + Sync {
    async fn stats(&self, organization_id: Uuid) -> Result<DashboardStats, Failure>;
}

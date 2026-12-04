use async_trait::async_trait;
use uuid::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::page::Page;
use crate::modules::products::application::repositories::find_products_criteria::FindProductsCriteria;
use crate::modules::products::domain::product::Product;

#[async_trait]
pub trait ProductRepository: Send + Sync {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Product>, Failure>;
    async fn find_by_ids(&self, organization_id: Uuid, ids: &[Uuid]) -> Result<Vec<Product>, Failure>;
    async fn find_many(&self, criteria: &FindProductsCriteria) -> Result<Page<Product>, Failure>;
    async fn sku_taken(&self, organization_id: Uuid, sku: &str, except: Option<Uuid>) -> Result<bool, Failure>;
    async fn create(&self, product: &Product) -> Result<Product, Failure>;
    async fn save(&self, product: &Product) -> Result<Product, Failure>;
}

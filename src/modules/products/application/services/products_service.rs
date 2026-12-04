use std::sync::Arc;

use uuid::Uuid;

use crate::common::application::errors::service_error::ServiceError;
use crate::common::domain::actor::Actor;
use crate::common::domain::page::Page;
use crate::common::domain::permission::Permission;
use crate::modules::products::application::repositories::find_products_criteria::FindProductsCriteria;
use crate::modules::products::application::repositories::product_repository::ProductRepository;
use crate::modules::products::domain::errors::product_error::ProductError;
use crate::modules::products::domain::product::Product;
use crate::modules::products::domain::product_details::ProductDetails;
use crate::modules::products::domain::product_status::ProductStatus;

pub struct ProductsService {
    products: Arc<dyn ProductRepository>,
}

impl ProductsService {
    pub fn new(products: Arc<dyn ProductRepository>) -> Self {
        Self { products }
    }

    pub async fn find_many(
        &self,
        actor: &Actor,
        criteria: FindProductsCriteria,
    ) -> Result<Page<Product>, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        let criteria = FindProductsCriteria {
            organization_id: actor.organization_id,
            ..criteria
        };

        Ok(self.products.find_many(&criteria).await?)
    }

    pub async fn find_by_id(&self, actor: &Actor, id: Uuid) -> Result<Product, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        Ok(self
            .products
            .find_by_id(actor.organization_id, id)
            .await?
            .ok_or(ProductError::NotFound(id))?)
    }

    pub async fn create(&self, actor: &Actor, details: ProductDetails) -> Result<Product, ServiceError> {
        actor.authorize(Permission::ManageProducts)?;

        let product = Product::create(actor.organization_id, details)?;
        self.ensure_sku_free(&product).await?;

        Ok(self.products.create(&product).await?)
    }

    pub async fn update(&self, actor: &Actor, id: Uuid, details: ProductDetails) -> Result<Product, ServiceError> {
        actor.authorize(Permission::ManageProducts)?;

        let mut product = self.find_by_id(actor, id).await?;
        product.update(details)?;
        self.ensure_sku_free(&product).await?;

        Ok(self.products.save(&product).await?)
    }

    pub async fn change_status(&self, actor: &Actor, id: Uuid, status: ProductStatus) -> Result<Product, ServiceError> {
        actor.authorize(Permission::ManageProducts)?;

        let mut product = self.find_by_id(actor, id).await?;
        product.move_to(status)?;

        Ok(self.products.save(&product).await?)
    }

    async fn ensure_sku_free(&self, product: &Product) -> Result<(), ServiceError> {
        let sku = &product.details().sku;

        if self
            .products
            .sku_taken(product.organization_id(), sku, Some(product.id()))
            .await?
        {
            return Err(ProductError::SkuTaken(sku.clone()).into());
        }

        Ok(())
    }
}

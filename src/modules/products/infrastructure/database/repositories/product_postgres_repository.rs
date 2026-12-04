use async_trait::async_trait;
use laravel::container::singleton;
use laravel::model::{create, update};
use laravel::str::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::page::Page;
use crate::common::infrastructure::database::ordering::ordered;
use crate::modules::products::application::mappers::product_mapper::ProductMapper;
use crate::modules::products::application::repositories::find_products_criteria::{
    FindProductsCriteria, ProductSortField,
};
use crate::modules::products::application::repositories::product_repository::ProductRepository;
use crate::modules::products::domain::product::Product;
use crate::modules::products::infrastructure::database::entities::product_entity::ProductEntity;

pub struct ProductPostgresRepository;

#[singleton(as = dyn ProductRepository)]
async fn product_postgres_repository() -> laravel::Result<ProductPostgresRepository> {
    Ok(ProductPostgresRepository)
}

#[async_trait]
impl ProductRepository for ProductPostgresRepository {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Product>, Failure> {
        let entity = ProductEntity::query()
            .filter(ProductEntity::organization_id.eq(organization_id))
            .filter(ProductEntity::id.eq(id))
            .first()
            .await?;

        entity.map(ProductMapper::to_product).transpose()
    }

    async fn find_by_ids(&self, organization_id: Uuid, ids: &[Uuid]) -> Result<Vec<Product>, Failure> {
        Ok(ProductEntity::query()
            .filter(ProductEntity::organization_id.eq(organization_id))
            .filter(ProductEntity::id.is_in(ids.iter().copied()))
            .get()
            .await?
            .into_iter()
            .map(ProductMapper::to_product)
            .collect::<Result<_, _>>()?)
    }

    async fn find_many(&self, criteria: &FindProductsCriteria) -> Result<Page<Product>, Failure> {
        let query = ProductEntity::query()
            .filter(ProductEntity::organization_id.eq(criteria.organization_id))
            .when_some(criteria.status, |query, status| {
                query.filter(ProductEntity::status.eq(status.as_str()))
            })
            .when_some(criteria.search.as_deref(), |query, search| {
                query.filter(ProductEntity::name.contains(search) | ProductEntity::sku.contains(search))
            });

        let total = query.clone().count().await?;
        let entities = query
            .order_by(match criteria.sort.field {
                ProductSortField::Name => ordered(ProductEntity::name, criteria.sort.direction),
                ProductSortField::Sku => ordered(ProductEntity::sku, criteria.sort.direction),
                ProductSortField::Price => ordered(ProductEntity::price_cents, criteria.sort.direction),
                ProductSortField::Status => ordered(ProductEntity::status, criteria.sort.direction),
            })
            .order_by(ProductEntity::id.asc())
            .for_page(criteria.page.into(), criteria.limit.into())
            .get()
            .await?;

        Ok(Page {
            items: entities
                .into_iter()
                .map(ProductMapper::to_product)
                .collect::<Result<_, _>>()?,
            total: total as u64,
        })
    }

    async fn sku_taken(&self, organization_id: Uuid, sku: &str, except: Option<Uuid>) -> Result<bool, Failure> {
        Ok(ProductEntity::query()
            .filter(ProductEntity::organization_id.eq(organization_id))
            .filter(ProductEntity::sku.eq(sku))
            .when_some(except, |query, id| query.filter(ProductEntity::id.ne(id)))
            .exists()
            .await?)
    }

    async fn create(&self, product: &Product) -> Result<Product, Failure> {
        let details = product.details();
        let entity = create!(ProductEntity {
            id: product.id(),
            organization_id: product.organization_id(),
            name: &details.name,
            sku: &details.sku,
            description: details.description.clone(),
            price_cents: details.price_cents,
            status: product.status().as_str(),
            created_at: product.created_at(),
        })
        .await?;

        ProductMapper::to_product(entity)
    }

    async fn save(&self, product: &Product) -> Result<Product, Failure> {
        let details = product.details();
        let mut entity = ProductEntity::find(product.id())
            .await?
            .ok_or("the product row is missing")?;

        update!(entity {
            name: &details.name,
            sku: &details.sku,
            description: details.description.clone(),
            price_cents: details.price_cents,
            status: product.status().as_str(),
        })
        .await?;

        ProductMapper::to_product(entity)
    }
}

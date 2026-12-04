use crate::common::application::errors::service_error::Failure;
use crate::modules::products::domain::product::Product;
use crate::modules::products::domain::product_details::ProductDetails;
use crate::modules::products::infrastructure::database::entities::product_entity::ProductEntity;
use crate::modules::products::interfaces::controllers::dtos::product_response_dto::ProductResponseDto;

pub struct ProductMapper;

impl ProductMapper {
    pub fn to_product(entity: ProductEntity) -> Result<Product, Failure> {
        Ok(Product::from_state(
            entity.id,
            entity.organization_id,
            ProductDetails {
                name: entity.name,
                sku: entity.sku,
                description: entity.description,
                price_cents: entity.price_cents,
            },
            entity.status.parse()?,
            entity.created_at,
        ))
    }

    pub fn to_response_dto(product: &Product) -> ProductResponseDto {
        let details = product.details();

        ProductResponseDto {
            id: product.id(),
            name: details.name.clone(),
            sku: details.sku.clone(),
            description: details.description.clone(),
            price_cents: details.price_cents,
            status: product.status().as_str(),
            next_statuses: product.next_statuses().iter().map(|status| status.as_str()).collect(),
            created_at: product.created_at(),
        }
    }
}

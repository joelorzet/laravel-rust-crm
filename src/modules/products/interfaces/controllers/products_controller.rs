use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::common::application::repositories::sort::{Sort, SortDirection};
use crate::common::interfaces::filters::domain_error_filter::{invalid_on, rejection};
use crate::common::interfaces::responses::pagination::{PER_PAGE, pagination};
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;
use crate::modules::products::application::mappers::product_mapper::ProductMapper;
use crate::modules::products::application::repositories::find_products_criteria::{
    FindProductsCriteria, ProductSortField,
};
use crate::modules::products::application::services::products_service::ProductsService;
use crate::modules::products::domain::errors::product_error::ProductError;
use crate::modules::products::domain::product_status::ProductStatus;
use crate::modules::products::interfaces::controllers::dtos::list_products_query_dto::ListProductsQueryDto;
use crate::modules::products::interfaces::controllers::dtos::save_product_dto::SaveProductDto;

#[derive(Deserialize)]
pub struct ProductParams {
    product: Uuid,
}

pub async fn index(
    current: CurrentMember,
    products: Inject<ProductsService>,
    Query(query): Query<ListProductsQueryDto>,
) -> laravel::Result<inertia::Page> {
    let search = Some(query.search.trim()).filter(|search| !search.is_empty());
    let status = query
        .status
        .as_deref()
        .and_then(|status| status.parse::<ProductStatus>().ok());

    let sort = Sort::parse(
        query.sort.as_deref(),
        query.direction.as_deref(),
        Sort::new(ProductSortField::Name, SortDirection::Asc),
    );

    let criteria = FindProductsCriteria {
        organization_id: current.actor.organization_id,
        page: query.page,
        limit: PER_PAGE,
        sort,
        search: search.map(str::to_owned),
        status,
    };
    let page = products.find_many(&current.actor, criteria).await.map_err(rejection)?;

    Ok(inertia::render(
        "Products/Index",
        props! {
            products => page.items.iter().map(ProductMapper::to_response_dto).collect::<Vec<_>>(),
            pagination => pagination(query.page, page.total),
            statuses => ProductStatus::ALL.map(ProductStatus::as_str),
            filters => json!({ "search": search, "status": status.map(ProductStatus::as_str), "sort": sort.field.as_str(), "direction": sort.direction.as_str() }),
        },
    ))
}

pub async fn store(
    current: CurrentMember,
    products: Inject<ProductsService>,
    Valid(dto): Valid<SaveProductDto>,
) -> laravel::Result<Redirect> {
    let product = products
        .create(&current.actor, dto.details())
        .await
        .map_err(field_of_error)?;

    inertia::flash("toast", format!("Added {}.", product.name()))?;

    Ok(Redirect::to(format!("/orgs/{}/products", current.slug())))
}

pub async fn update(
    current: CurrentMember,
    products: Inject<ProductsService>,
    Params(params): Params<ProductParams>,
    Valid(dto): Valid<SaveProductDto>,
) -> laravel::Result<Redirect> {
    let product = products
        .update(&current.actor, params.product, dto.details())
        .await
        .map_err(field_of_error)?;

    inertia::flash("toast", format!("Saved {}.", product.name()))?;

    Ok(Redirect::to(format!("/orgs/{}/products", current.slug())))
}

/// A SKU problem belongs beside the SKU field; anything else beside the name.
fn field_of_error(error: crate::common::application::errors::service_error::ServiceError) -> laravel::Error {
    let field = match error.rejection::<ProductError>() {
        Some(ProductError::SkuTaken(_) | ProductError::InvalidSku) => "sku",
        Some(ProductError::NegativePrice) => "price",
        _ => "name",
    };

    invalid_on(field)(error)
}

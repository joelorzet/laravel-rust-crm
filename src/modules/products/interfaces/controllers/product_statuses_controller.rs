use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Deserialize;
use uuid::Uuid;

use crate::common::interfaces::filters::domain_error_filter::invalid_on;
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;
use crate::modules::products::application::services::products_service::ProductsService;
use crate::modules::products::domain::product_status::ProductStatus;
use crate::modules::products::interfaces::controllers::dtos::change_product_status_dto::ChangeProductStatusDto;

#[derive(Deserialize)]
pub struct ProductParams {
    product: Uuid,
}

pub async fn update(
    current: CurrentMember,
    products: Inject<ProductsService>,
    Params(params): Params<ProductParams>,
    Valid(dto): Valid<ChangeProductStatusDto>,
) -> laravel::Result<Redirect> {
    let Ok(status) = dto.status.parse::<ProductStatus>() else {
        invalid!(status => "Choose a valid status.");
    };

    let product = products
        .change_status(&current.actor, params.product, status)
        .await
        .map_err(invalid_on("status"))?;

    inertia::flash("toast", format!("{} is now {}.", product.name(), product.status()))?;

    Ok(Redirect::back())
}

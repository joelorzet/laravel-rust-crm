use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Deserialize;
use uuid::Uuid;

use crate::common::interfaces::filters::domain_error_filter::invalid_on;
use crate::modules::orders::application::services::orders_service::OrdersService;
use crate::modules::orders::domain::order_status::OrderStatus;
use crate::modules::orders::interfaces::controllers::dtos::change_order_status_dto::ChangeOrderStatusDto;
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;

#[derive(Deserialize)]
pub struct OrderParams {
    order: Uuid,
}

pub async fn update(
    current: CurrentMember,
    orders: Inject<OrdersService>,
    Params(params): Params<OrderParams>,
    Valid(dto): Valid<ChangeOrderStatusDto>,
) -> laravel::Result<Redirect> {
    let Ok(status) = dto.status.parse::<OrderStatus>() else {
        invalid!(status => "Choose a valid status.");
    };

    let order = orders
        .change_status(&current.actor, params.order, status)
        .await
        .map_err(invalid_on("status"))?;

    inertia::flash("toast", format!("Order #{} is now {}.", order.number(), order.status()))?;

    Ok(Redirect::to(format!("/orgs/{}/orders/{}", current.slug(), order.id())))
}

use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::common::application::repositories::sort::{Sort, SortDirection};
use crate::common::domain::permission::Permission;
use crate::common::interfaces::filters::domain_error_filter::{invalid_on, rejection};
use crate::common::interfaces::responses::pagination::{PER_PAGE, pagination};
use crate::modules::customers::application::services::customers_service::CustomersService;
use crate::modules::orders::application::mappers::order_mapper::OrderMapper;
use crate::modules::orders::application::repositories::find_orders_criteria::{FindOrdersCriteria, OrderSortField};
use crate::modules::orders::application::services::orders_service::OrdersService;
use crate::modules::orders::domain::order_status::OrderStatus;
use crate::modules::orders::interfaces::controllers::dtos::create_order_dto::CreateOrderDto;
use crate::modules::orders::interfaces::controllers::dtos::list_orders_query_dto::ListOrdersQueryDto;
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;
use crate::modules::products::application::repositories::find_products_criteria::{
    FindProductsCriteria, ProductSortField,
};
use crate::modules::products::application::services::products_service::ProductsService;
use crate::modules::products::domain::product_status::ProductStatus;

#[derive(Deserialize)]
pub struct OrderParams {
    order: Uuid,
}

pub async fn index(
    current: CurrentMember,
    orders: Inject<OrdersService>,
    Query(query): Query<ListOrdersQueryDto>,
) -> laravel::Result<inertia::Page> {
    let status = query
        .status
        .as_deref()
        .and_then(|status| status.parse::<OrderStatus>().ok());

    let sort = Sort::parse(
        query.sort.as_deref(),
        query.direction.as_deref(),
        Sort::new(OrderSortField::Number, SortDirection::Desc),
    );

    let criteria = FindOrdersCriteria {
        organization_id: current.actor.organization_id,
        page: query.page,
        limit: PER_PAGE,
        sort,
        status,
        customer_id: None,
    };
    let page = orders.find_many(&current.actor, criteria).await.map_err(rejection)?;

    Ok(inertia::render(
        "Orders/Index",
        props! {
            orders => page.items.iter().map(OrderMapper::to_response_dto).collect::<Vec<_>>(),
            pagination => pagination(query.page, page.total),
            filters => json!({ "status": status.map(OrderStatus::as_str), "sort": sort.field.as_str(), "direction": sort.direction.as_str() }),
            statuses => OrderStatus::ALL.map(OrderStatus::as_str),
        },
    ))
}

pub async fn create(
    current: CurrentMember,
    customers: Inject<CustomersService>,
    products: Inject<ProductsService>,
) -> laravel::Result<inertia::Page> {
    current
        .actor
        .authorize(Permission::ManageOrders)
        .map_err(|error| rejection(error.into()))?;

    let customers = customers.find_all(&current.actor).await.map_err(rejection)?;
    let products = products
        .find_many(
            &current.actor,
            FindProductsCriteria {
                organization_id: current.actor.organization_id,
                page: 1,
                limit: 500,
                search: None,
                status: Some(ProductStatus::Active),
                sort: Sort::new(ProductSortField::Name, SortDirection::Asc),
            },
        )
        .await
        .map_err(rejection)?;

    Ok(inertia::render(
        "Orders/Create",
        props! {
            customers => customers
                .iter()
                .map(|customer| json!({ "id": customer.id(), "name": customer.details().name }))
                .collect::<Vec<_>>(),
            products => products
                .items
                .iter()
                .map(|product| json!({
                    "id": product.id(),
                    "name": product.name(),
                    "sku": product.details().sku,
                    "priceCents": product.price_cents(),
                }))
                .collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(
    current: CurrentMember,
    orders: Inject<OrdersService>,
    Valid(dto): Valid<CreateOrderDto>,
) -> laravel::Result<Redirect> {
    let order = orders
        .create(&current.actor, dto.customer_id, &dto.lines())
        .await
        .map_err(invalid_on("items"))?;

    inertia::flash("toast", format!("Order #{} created.", order.number()))?;

    Ok(Redirect::to(format!("/orgs/{}/orders/{}", current.slug(), order.id())))
}

pub async fn show(
    current: CurrentMember,
    orders: Inject<OrdersService>,
    Params(params): Params<OrderParams>,
) -> laravel::Result<inertia::Page> {
    let order = orders
        .find_by_id(&current.actor, params.order)
        .await
        .map_err(rejection)?;

    Ok(inertia::render(
        "Orders/Show",
        props! { order => OrderMapper::to_response_dto(&order) },
    ))
}

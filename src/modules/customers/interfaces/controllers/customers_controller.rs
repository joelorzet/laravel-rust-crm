use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::common::application::repositories::sort::{Sort, SortDirection};
use crate::common::interfaces::filters::domain_error_filter::{invalid_on, rejection};
use crate::common::interfaces::responses::pagination::{PER_PAGE, pagination};
use crate::modules::customers::application::mappers::customer_mapper::CustomerMapper;
use crate::modules::customers::application::repositories::find_customers_criteria::{
    CustomerSortField, FindCustomersCriteria,
};
use crate::modules::customers::application::services::customers_service::CustomersService;
use crate::modules::customers::domain::customer_status::CustomerStatus;
use crate::modules::customers::interfaces::controllers::dtos::list_customers_query_dto::ListCustomersQueryDto;
use crate::modules::customers::interfaces::controllers::dtos::save_customer_dto::SaveCustomerDto;
use crate::modules::organizations::interfaces::extractors::current_member::CurrentMember;

#[derive(Deserialize)]
pub struct CustomerParams {
    customer: Uuid,
}

pub async fn index(
    current: CurrentMember,
    customers: Inject<CustomersService>,
    Query(query): Query<ListCustomersQueryDto>,
) -> laravel::Result<inertia::Page> {
    let search = Some(query.search.trim()).filter(|search| !search.is_empty());
    let status = query
        .status
        .as_deref()
        .and_then(|status| status.parse::<CustomerStatus>().ok());

    let sort = Sort::parse(
        query.sort.as_deref(),
        query.direction.as_deref(),
        Sort::new(CustomerSortField::CreatedAt, SortDirection::Desc),
    );

    let criteria = FindCustomersCriteria {
        organization_id: current.actor.organization_id,
        page: query.page,
        limit: PER_PAGE,
        sort,
        search: search.map(str::to_owned),
        status,
    };
    let page = customers.find_many(&current.actor, criteria).await.map_err(rejection)?;

    Ok(inertia::render(
        "Customers/Index",
        props! {
            customers => page.items.iter().map(CustomerMapper::to_response_dto).collect::<Vec<_>>(),
            pagination => pagination(query.page, page.total),
            filters => json!({ "search": search, "status": status.map(CustomerStatus::as_str), "sort": sort.field.as_str(), "direction": sort.direction.as_str() }),
            statuses => CustomerStatus::ALL.map(CustomerStatus::as_str),
        },
    ))
}

pub async fn store(
    current: CurrentMember,
    customers: Inject<CustomersService>,
    Valid(dto): Valid<SaveCustomerDto>,
) -> laravel::Result<Redirect> {
    let Ok(status) = dto.status.parse::<CustomerStatus>() else {
        invalid!(status => "Choose a valid status.");
    };

    let customer = customers
        .create(&current.actor, dto.details(), status)
        .await
        .map_err(invalid_on("name"))?;

    inertia::flash("toast", format!("Added {}.", customer.details().name))?;

    Ok(Redirect::to(format!(
        "/orgs/{}/customers/{}",
        current.slug(),
        customer.id()
    )))
}

pub async fn show(
    current: CurrentMember,
    customers: Inject<CustomersService>,
    Params(params): Params<CustomerParams>,
) -> laravel::Result<inertia::Page> {
    let customer = customers
        .find_by_id(&current.actor, params.customer)
        .await
        .map_err(rejection)?;

    Ok(inertia::render(
        "Customers/Show",
        props! {
            customer => CustomerMapper::to_response_dto(&customer),
            statuses => CustomerStatus::ALL.map(CustomerStatus::as_str),
        },
    ))
}

pub async fn update(
    current: CurrentMember,
    customers: Inject<CustomersService>,
    Params(params): Params<CustomerParams>,
    Valid(dto): Valid<SaveCustomerDto>,
) -> laravel::Result<Redirect> {
    let Ok(status) = dto.status.parse::<CustomerStatus>() else {
        invalid!(status => "Choose a valid status.");
    };

    let customer = customers
        .update(&current.actor, params.customer, dto.details(), status)
        .await
        .map_err(invalid_on("name"))?;

    inertia::flash("toast", format!("Saved {}.", customer.details().name))?;

    Ok(Redirect::to(format!(
        "/orgs/{}/customers/{}",
        current.slug(),
        customer.id()
    )))
}

pub async fn destroy(
    current: CurrentMember,
    customers: Inject<CustomersService>,
    Params(params): Params<CustomerParams>,
) -> laravel::Result<Redirect> {
    customers
        .remove(&current.actor, params.customer)
        .await
        .map_err(rejection)?;

    inertia::flash("toast", "Customer deleted.")?;

    Ok(Redirect::to(format!("/orgs/{}/customers", current.slug())))
}

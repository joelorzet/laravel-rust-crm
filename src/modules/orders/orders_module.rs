use laravel::auth::Authenticate;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::modules::customers::application::repositories::customer_repository::CustomerRepository;
use crate::modules::events::application::repositories::event_publisher_repository::EventPublisher;
use crate::modules::orders::application::repositories::order_repository::OrderRepository;
use crate::modules::orders::application::services::orders_service::OrdersService;
use crate::modules::orders::interfaces::controllers::{order_statuses_controller, orders_controller};
use crate::modules::products::application::repositories::product_repository::ProductRepository;

#[singleton]
async fn orders_service(
    orders: Inject<dyn OrderRepository>,
    customers: Inject<dyn CustomerRepository>,
    products: Inject<dyn ProductRepository>,
    events: Inject<dyn EventPublisher>,
) -> laravel::Result<OrdersService> {
    Ok(OrdersService::new(
        orders.into(),
        customers.into(),
        products.into(),
        events.into(),
    ))
}

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/orgs/{organization}/orders", orders_controller::index);
        route.get("/orgs/{organization}/orders/create", orders_controller::create);
        route.post("/orgs/{organization}/orders", orders_controller::store);
        route.get("/orgs/{organization}/orders/{order}", orders_controller::show);
        route.put(
            "/orgs/{organization}/orders/{order}/status",
            order_statuses_controller::update,
        );
    });
}

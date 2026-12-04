use laravel::auth::Authenticate;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::modules::customers::application::repositories::customer_repository::CustomerRepository;
use crate::modules::customers::application::services::customers_service::CustomersService;
use crate::modules::customers::interfaces::controllers::customers_controller;

#[singleton]
async fn customers_service(customers: Inject<dyn CustomerRepository>) -> laravel::Result<CustomersService> {
    Ok(CustomersService::new(customers.into()))
}

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/orgs/{organization}/customers", customers_controller::index);
        route.post("/orgs/{organization}/customers", customers_controller::store);
        route.get("/orgs/{organization}/customers/{customer}", customers_controller::show);
        route.put(
            "/orgs/{organization}/customers/{customer}",
            customers_controller::update,
        );
        route.delete(
            "/orgs/{organization}/customers/{customer}",
            customers_controller::destroy,
        );
    });
}

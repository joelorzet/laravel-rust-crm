use laravel::auth::Authenticate;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::modules::products::application::repositories::product_repository::ProductRepository;
use crate::modules::products::application::services::products_service::ProductsService;
use crate::modules::products::interfaces::controllers::{product_statuses_controller, products_controller};

#[singleton]
async fn products_service(products: Inject<dyn ProductRepository>) -> laravel::Result<ProductsService> {
    Ok(ProductsService::new(products.into()))
}

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/orgs/{organization}/products", products_controller::index);
        route.post("/orgs/{organization}/products", products_controller::store);
        route.put("/orgs/{organization}/products/{product}", products_controller::update);
        route.put(
            "/orgs/{organization}/products/{product}/status",
            product_statuses_controller::update,
        );
    });
}

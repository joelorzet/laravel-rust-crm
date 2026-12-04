use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::modules::{auth, customers, dashboard, orders, organizations, products, projects};

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/orgs"));

    auth::routes(route);
    organizations::routes(route);
    dashboard::routes(route);
    customers::routes(route);
    products::routes(route);
    orders::routes(route);
    projects::routes(route);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

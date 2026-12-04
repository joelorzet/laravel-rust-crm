use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::modules::auth::interfaces::controllers::{registrations_controller, sessions_controller};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions_controller::create);
        route.post("/login", sessions_controller::store);
        route.get("/register", registrations_controller::create);
        route.post("/register", registrations_controller::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions_controller::destroy);
    });
}

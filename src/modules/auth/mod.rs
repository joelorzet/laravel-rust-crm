//! Sign-up, login and logout on Laravel's session guard. The framework is the service here,
//! so this module has interfaces only.

pub mod auth_module;
pub mod interfaces;

pub use auth_module::routes;

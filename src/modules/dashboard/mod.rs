//! A read-only view across the other modules. It owns no data of its own.

pub mod application;
pub mod dashboard_module;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

pub use dashboard_module::routes;

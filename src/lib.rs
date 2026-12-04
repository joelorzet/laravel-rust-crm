// Lets `#[laravel::test]` inside `src/` find `app::testing::create`, as tests in `tests/` do...
extern crate self as app;

mod app_module;
pub mod common;
mod console;
pub mod modules;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app_module::{configure, create};

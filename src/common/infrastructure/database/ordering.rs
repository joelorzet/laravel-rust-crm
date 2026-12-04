use laravel::db::{Decode, Order};
use laravel::model::Column;

use crate::common::application::repositories::sort::SortDirection;

pub fn ordered<M, T: Decode>(column: Column<M, T>, direction: SortDirection) -> Order {
    match direction {
        SortDirection::Asc => column.asc(),
        SortDirection::Desc => column.desc(),
    }
}

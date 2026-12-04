use crate::modules::products::domain::product_status::ProductStatus::{self, *};

/// The statuses a product in `from` may move to. Once on sale, a product never goes back to draft.
pub fn allowed_statuses(from: ProductStatus) -> &'static [ProductStatus] {
    match from {
        Draft => &[Active],
        Active => &[Archived],
        Archived => &[Active],
    }
}

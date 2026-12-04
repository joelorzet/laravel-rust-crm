use uuid::Uuid;

use crate::modules::products::domain::product_status::ProductStatus;

use crate::common::application::repositories::sort::Sort;

crate::sort_fields!(ProductSortField {
    Name => "name",
    Sku => "sku",
    Price => "price",
    Status => "status",
});

#[derive(Clone, Debug, PartialEq)]
pub struct FindProductsCriteria {
    pub organization_id: Uuid,
    pub page: u32,
    pub limit: u32,
    pub search: Option<String>,
    pub status: Option<ProductStatus>,
    pub sort: Sort<ProductSortField>,
}

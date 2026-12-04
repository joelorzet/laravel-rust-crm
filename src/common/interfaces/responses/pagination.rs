use serde_json::{Value, json};

pub const PER_PAGE: u32 = 10;

pub fn pagination(page: u32, total: u64) -> Value {
    json!({
        "page": page,
        "perPage": PER_PAGE,
        "total": total,
        "lastPage": total.div_ceil(PER_PAGE.into()).max(1),
    })
}

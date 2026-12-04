use laravel::model::model;
use laravel::str::Uuid;

#[model(table = "order_items")]
pub struct OrderItemEntity {
    pub id: i64,
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub unit_price_cents: i64,
    pub quantity: i32,
}

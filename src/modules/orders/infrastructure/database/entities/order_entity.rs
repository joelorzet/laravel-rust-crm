use laravel::model::{BelongsTo, HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::modules::customers::infrastructure::database::entities::customer_entity::CustomerEntity;
use crate::modules::orders::infrastructure::database::entities::order_item_entity::OrderItemEntity;

#[model(table = "orders")]
pub struct OrderEntity {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub number: i64,
    pub customer_id: Uuid,
    pub status: String,
    pub total_cents: i64,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<CustomerEntity>,
    #[has_many(foreign_key = "order_id")]
    pub items: HasMany<OrderItemEntity>,
}

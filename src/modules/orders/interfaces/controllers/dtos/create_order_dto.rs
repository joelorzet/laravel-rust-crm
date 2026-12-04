use uuid::Uuid;

use crate::modules::orders::domain::order_line::OrderLine;

#[laravel::input]
#[validate(authenticated)]
pub struct CreateOrderDto {
    #[validate(required)]
    pub customer_id: Uuid,
    #[validate(required, min_items(1), max_items(50))]
    pub items: Vec<OrderLineDto>,
}

#[laravel::input]
pub struct OrderLineDto {
    #[validate(required)]
    pub product_id: Uuid,
    #[validate(required, min_value(1), max_value(10000))]
    pub quantity: u32,
}

impl CreateOrderDto {
    pub fn lines(&self) -> Vec<OrderLine> {
        self.items
            .iter()
            .map(|item| OrderLine {
                product_id: item.product_id,
                quantity: item.quantity,
            })
            .collect()
    }
}

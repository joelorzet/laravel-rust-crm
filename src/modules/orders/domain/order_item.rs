use uuid::Uuid;

/// A line on an order. The name and price are copied from the product when the order is
/// created, so changing a product later never changes an order already taken.
#[derive(Clone, Debug, PartialEq)]
pub struct OrderItem {
    pub product_id: Uuid,
    pub product_name: String,
    pub unit_price_cents: i64,
    pub quantity: u32,
}

impl OrderItem {
    pub fn subtotal_cents(&self) -> i64 {
        self.unit_price_cents * i64::from(self.quantity)
    }
}

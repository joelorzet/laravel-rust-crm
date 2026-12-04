use uuid::Uuid;

/// What someone asks for: a product and how many. It becomes an `OrderItem` once the product
/// is found and its price is copied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrderLine {
    pub product_id: Uuid,
    pub quantity: u32,
}

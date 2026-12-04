use crate::modules::products::domain::product_details::ProductDetails;

#[laravel::input]
#[validate(authenticated)]
pub struct SaveProductDto {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(64))]
    pub sku: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    /// In the currency's main unit, such as `19.99`.
    #[validate(required, min_value(0.0), max_value(10000000.0))]
    pub price: f64,
}

impl SaveProductDto {
    pub fn details(&self) -> ProductDetails {
        ProductDetails {
            name: self.name.clone(),
            sku: self.sku.clone(),
            description: self.description.clone(),
            price_cents: (self.price * 100.0).round() as i64,
        }
    }
}

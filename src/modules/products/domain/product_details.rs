use crate::modules::products::domain::errors::product_error::ProductError;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProductDetails {
    pub name: String,
    pub sku: String,
    pub description: Option<String>,
    pub price_cents: i64,
}

impl ProductDetails {
    pub fn validated(self) -> Result<Self, ProductError> {
        let name = self.name.trim().to_owned();
        let sku = self.sku.trim().to_uppercase();

        if name.is_empty() {
            return Err(ProductError::NameRequired);
        }

        if sku.is_empty() || !sku.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(ProductError::InvalidSku);
        }

        if self.price_cents < 0 {
            return Err(ProductError::NegativePrice);
        }

        Ok(Self {
            name,
            sku,
            description: self
                .description
                .map(|description| description.trim().to_owned())
                .filter(|description| !description.is_empty()),
            ..self
        })
    }
}

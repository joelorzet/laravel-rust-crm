use uuid::Uuid;

use crate::modules::products::domain::errors::product_error::ProductError;
use crate::modules::products::domain::product::Product;
use crate::modules::products::domain::product_details::ProductDetails;
use crate::modules::products::domain::product_status::ProductStatus;

fn details(sku: &str, price_cents: i64) -> ProductDetails {
    ProductDetails {
        name: "Widget".into(),
        sku: sku.into(),
        price_cents,
        ..Default::default()
    }
}

#[test]
fn a_sku_is_stored_in_capitals() {
    let product = Product::create(Uuid::nil(), details(" wid-001 ", 1500)).unwrap();

    assert_eq!(product.details().sku, "WID-001");
}

#[test]
fn a_product_refuses_a_bad_sku_or_a_negative_price() {
    assert_eq!(
        Product::create(Uuid::nil(), details("wid 001", 1)),
        Err(ProductError::InvalidSku)
    );
    assert_eq!(
        Product::create(Uuid::nil(), details("WID", -1)),
        Err(ProductError::NegativePrice)
    );
}

#[test]
fn a_new_product_is_a_draft_nobody_can_order() {
    let product = Product::create(Uuid::nil(), details("WID", 1)).unwrap();

    assert_eq!(product.status(), ProductStatus::Draft);
    assert!(!product.is_orderable());
}

#[test]
fn a_product_goes_on_sale_retires_and_comes_back_but_never_to_draft() {
    let mut product = Product::create(Uuid::nil(), details("WID", 1)).unwrap();

    product.move_to(ProductStatus::Active).unwrap();
    assert!(product.is_orderable());

    product.move_to(ProductStatus::Archived).unwrap();
    assert!(!product.is_orderable());

    assert_eq!(
        product.move_to(ProductStatus::Draft),
        Err(ProductError::Transition {
            from: ProductStatus::Archived,
            to: ProductStatus::Draft,
        })
    );

    product.move_to(ProductStatus::Active).unwrap();
    assert_eq!(product.next_statuses(), [ProductStatus::Archived]);
}

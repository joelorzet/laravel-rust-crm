use crate::modules::organizations::domain::errors::organization_error::OrganizationError;
use crate::modules::organizations::domain::organization::{Organization, slugify};

#[test]
fn a_slug_keeps_only_url_safe_words() {
    assert_eq!(slugify("  Acme, Inc. — Sales  "), "acme-inc-sales");
    assert_eq!(slugify("!!!"), "organization");
}

#[test]
fn an_organization_needs_a_name() {
    assert_eq!(
        Organization::create("   ", "x".into()),
        Err(OrganizationError::NameRequired)
    );
    assert_eq!(Organization::create(" Acme ", "acme".into()).unwrap().name, "Acme");
}

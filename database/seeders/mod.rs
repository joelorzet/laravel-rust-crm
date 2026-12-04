//! Demo data for trying the CRM locally. Every account's password is `password`:
//!
//! | Email              | Acme Inc. | Globex  |
//! | ------------------ | --------- | ------- |
//! | owner@acme.test    | owner     | viewer  |
//! | admin@acme.test    | admin     |         |
//! | member@acme.test   | member    |         |
//! | viewer@acme.test   | viewer    |         |
//! | owner@globex.test  |           | owner   |

use laravel::db::seeder;
use laravel::model::create;

use crate::common::domain::actor::Actor;
use crate::common::domain::role::Role;
use crate::modules::customers::application::services::customers_service::CustomersService;
use crate::modules::customers::domain::customer::Customer;
use crate::modules::customers::domain::customer_details::CustomerDetails;
use crate::modules::customers::domain::customer_status::CustomerStatus;
use crate::modules::orders::application::services::orders_service::OrdersService;
use crate::modules::orders::domain::order_line::OrderLine;
use crate::modules::orders::domain::order_status::OrderStatus;
use crate::modules::organizations::application::services::members_service::MembersService;
use crate::modules::organizations::application::services::organizations_service::OrganizationsService;
use crate::modules::products::application::services::products_service::ProductsService;
use crate::modules::products::domain::product::Product;
use crate::modules::products::domain::product_details::ProductDetails;
use crate::modules::products::domain::product_status::ProductStatus;
use crate::modules::projects::application::services::projects_service::ProjectsService;
use crate::modules::projects::domain::project_status::ProjectStatus;
use crate::modules::users::infrastructure::database::entities::user_entity::UserEntity;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let owner = user("Olivia Owner", "owner@acme.test").await?;
    let admin = user("Adam Admin", "admin@acme.test").await?;
    let member = user("Mia Member", "member@acme.test").await?;
    let viewer = user("Victor Viewer", "viewer@acme.test").await?;
    let globex_owner = user("Gina Globex", "owner@globex.test").await?;

    let organizations = laravel::resolve::<OrganizationsService>().await?;
    let members = laravel::resolve::<MembersService>().await?;

    let acme = organizations.create("Acme Inc.", owner.id).await?;
    let acme_owner = actor(&owner, acme.id, Role::Owner);
    for (user, role) in [(&admin, Role::Admin), (&member, Role::Member), (&viewer, Role::Viewer)] {
        members.add(&acme_owner, &user.email, role).await?;
    }

    let globex = organizations.create("Globex", globex_owner.id).await?;
    members
        .add(
            &actor(&globex_owner, globex.id, Role::Owner),
            &owner.email,
            Role::Viewer,
        )
        .await?;

    let customers = seed_customers(&acme_owner).await?;
    let products = seed_products(&acme_owner).await?;
    seed_orders(&actor(&member, acme.id, Role::Member), &customers, &products).await?;
    seed_projects(&acme_owner).await?;

    Ok(())
}

async fn user(name: &str, email: &str) -> laravel::Result<UserEntity> {
    create!(UserEntity::factory() { name, email }).await
}

fn actor(user: &UserEntity, organization_id: laravel::str::Uuid, role: Role) -> Actor {
    Actor {
        user_id: user.id,
        organization_id,
        role,
    }
}

async fn seed_customers(actor: &Actor) -> laravel::Result<Vec<Customer>> {
    let customers = laravel::resolve::<CustomersService>().await?;
    let people = [
        ("Ada Lovelace", "Analytical Engines", CustomerStatus::Active),
        ("Alan Turing", "Bletchley Labs", CustomerStatus::Active),
        ("Grace Hopper", "Cobol Systems", CustomerStatus::Active),
        ("Katherine Johnson", "Orbital Dynamics", CustomerStatus::Lead),
        ("Linus Pauling", "Helix Chemicals", CustomerStatus::Lead),
        ("Margaret Hamilton", "Apollo Software", CustomerStatus::Active),
        ("Claude Shannon", "Information Works", CustomerStatus::Churned),
        ("Hedy Lamarr", "Frequency Hopping Co.", CustomerStatus::Lead),
    ];

    let mut created = Vec::new();
    for (name, company, status) in people {
        let email = format!("{}@example.com", name.split(' ').next().unwrap_or(name).to_lowercase());
        let details = CustomerDetails {
            name: name.into(),
            email: Some(email),
            company: Some(company.into()),
            ..Default::default()
        };

        created.push(customers.create(actor, details, status).await?);
    }

    Ok(created)
}

async fn seed_products(actor: &Actor) -> laravel::Result<Vec<Product>> {
    let products = laravel::resolve::<ProductsService>().await?;
    let catalog = [
        ("Starter plan", "PLAN-START", 4_900, vec![ProductStatus::Active]),
        ("Growth plan", "PLAN-GROW", 14_900, vec![ProductStatus::Active]),
        ("Enterprise plan", "PLAN-ENT", 49_900, vec![ProductStatus::Active]),
        ("Onboarding session", "SVC-ONBOARD", 25_000, vec![ProductStatus::Active]),
        ("Priority support", "SVC-SUPPORT", 9_900, vec![ProductStatus::Active]),
        (
            "Legacy add-on",
            "ADD-LEGACY",
            1_900,
            vec![ProductStatus::Active, ProductStatus::Archived],
        ),
        ("API access", "ADD-API", 2_900, vec![]),
    ];

    let mut created = Vec::new();
    for (name, sku, price_cents, statuses) in catalog {
        let details = ProductDetails {
            name: name.into(),
            sku: sku.into(),
            description: None,
            price_cents,
        };

        let mut product = products.create(actor, details).await?;
        for status in statuses {
            product = products.change_status(actor, product.id(), status).await?;
        }

        created.push(product);
    }

    Ok(created)
}

async fn seed_orders(actor: &Actor, customers: &[Customer], products: &[Product]) -> laravel::Result<()> {
    let orders = laravel::resolve::<OrdersService>().await?;
    let plan = [
        (
            0,
            vec![(1, 1), (3, 1)],
            vec![OrderStatus::Placed, OrderStatus::Paid, OrderStatus::Fulfilled],
        ),
        (1, vec![(2, 1)], vec![OrderStatus::Placed, OrderStatus::Paid]),
        (2, vec![(0, 3), (4, 3)], vec![OrderStatus::Placed]),
        (
            5,
            vec![(2, 1), (3, 2)],
            vec![OrderStatus::Placed, OrderStatus::Paid, OrderStatus::Fulfilled],
        ),
        (0, vec![(4, 1)], vec![]),
        (6, vec![(0, 1)], vec![OrderStatus::Cancelled]),
    ];

    for (customer, lines, statuses) in plan {
        let lines: Vec<_> = lines
            .into_iter()
            .map(|(product, quantity)| OrderLine {
                product_id: products[product].id(),
                quantity,
            })
            .collect();
        let order = orders.create(actor, customers[customer].id(), &lines).await?;

        for status in statuses {
            orders.change_status(actor, order.id(), status).await?;
        }
    }

    Ok(())
}

async fn seed_projects(actor: &Actor) -> laravel::Result<()> {
    let projects = laravel::resolve::<ProjectsService>().await?;
    let plan = [
        (
            "Website relaunch",
            "New marketing site and pricing page.",
            vec![ProjectStatus::Active],
        ),
        (
            "Customer portal",
            "Self-service invoices and plan changes.",
            vec![ProjectStatus::Active],
        ),
        ("Q1 sales push", "Outbound campaign for the new Growth plan.", vec![]),
        (
            "Old CRM migration",
            "Moved everything off the spreadsheet.",
            vec![ProjectStatus::Active, ProjectStatus::Archived],
        ),
    ];

    for (name, description, statuses) in plan {
        let project = projects.create(actor, name, Some(description.into())).await?;

        for status in statuses {
            projects.change_status(actor, project.id(), status).await?;
        }
    }

    Ok(())
}

# Architecture

The backend is one Rust crate organized by **module**, and each module by **layer**. Business rules sit in the
middle and know nothing about HTTP, Postgres or the framework; anything external is reached through a trait the
module owns, and the framework side implements it.

## Modules

| Module | Kind | Holds |
| --- | --- | --- |
| `organizations` | resource | Tenants and memberships, the `CurrentMember` extractor |
| `users` | resource | The signed-in person (`UserEntity` is the session guard's model) |
| `customers` | resource | Leads and customers |
| `products` | resource | The catalog |
| `orders` | resource | Orders and their items |
| `projects` | resource | Internal projects |
| `dashboard` | view | Read-only figures across the other modules |
| `events` | capability | `EventPublisher`: modules announce facts without knowing who listens |
| `auth` | capability | Log in, register and log out on the framework's session guard |

A **resource** module owns data, rules and routes. A **capability** module offers something to the others and
holds no relation to them, so adding a module that uses it changes nothing inside it.

## The four layers

```mermaid
flowchart LR
    interfaces["interfaces/<br/>controllers, DTOs, extractors"] --> application
    application["application/<br/>services, repository traits, mappers"] --> domain["domain/<br/>entities, states, rules, errors"]
    infrastructure["infrastructure/<br/>#[model] entities, repositories"] -. implements .-> application
    infrastructure --> domain
```

| Layer | Holds | Depends on |
| --- | --- | --- |
| `domain/` | The entity, its state, enums, errors, rules and maps | nothing |
| `application/` | Services, repository traits, mappers | `domain/` |
| `infrastructure/` | Database entities (`#[model]`) and the repositories that implement the traits | `domain/`, `application/` traits |
| `interfaces/` | Controllers, DTOs, extractors | `application/` |

`tests/architecture.rs` runs with the rest of the suite. It fails when a file under `domain/` or `application/`
mentions the framework, or when `domain/` reaches into another layer, so the rule doesn't rely on review.

## A module, file by file

```
src/modules/products/
  mod.rs                                          declares the layers
  products_module.rs                              wires the service, registers the routes
  domain/
    product.rs  product_details.rs  product_status.rs
    errors/product_error.rs
    maps/status_transitions.rs                    which status may follow which
    tests/product_test.rs
  application/
    repositories/product_repository.rs           trait ProductRepository
    repositories/find_products_criteria.rs       filters, paging and sort for lists
    services/products_service.rs                 ProductsService
    mappers/product_mapper.rs                    entity → domain, domain → response DTO
  infrastructure/database/
    entities/product_entity.rs                   #[model(table = "products")]
    repositories/product_postgres_repository.rs  impl ProductRepository
  interfaces/controllers/
    products_controller.rs  product_statuses_controller.rs
    dtos/  tests/
```

`src/common/` holds what every module shares in the same layers: the `Actor`, `Role` and `Permission` types and the
role-to-permission map, the error types, `Page`, sorting, the error-to-HTTP filter, pagination and the Inertia
middleware.

## How a request flows

Archiving a project, from click to database:

1. **Route.** `projects_module.rs` maps `PUT /orgs/{organization}/projects/{project}/status` to
   `project_statuses_controller::update`.
2. **Extractors.** `CurrentMember` resolves the organization from the URL and the user's role in it. A non-member
   gets a 404. `Valid<ChangeProjectStatusDto>` validates the body.
3. **Controller.** It parses the status and calls `projects.change_status(&actor, id, status)`.
4. **Service.** `ProjectsService` checks `actor.authorize(Permission::ManageProjects)`, loads the project through
   `ProjectRepository`, lets the domain decide with `project.move_to(status)?`, saves it, and publishes
   `project.archived` through `EventPublisher`.
5. **Response.** The controller flashes a toast and redirects. Any error goes through the error filter (below).

Inside a service the order is always the same: authorize, let the domain decide, record, announce.

## Wiring

Each module file builds its service from traits with the framework's container:

```rust
#[singleton]
async fn projects_service(
    projects: Inject<dyn ProjectRepository>,
    events: Inject<dyn EventPublisher>,
) -> laravel::Result<ProjectsService> {
    Ok(ProjectsService::new(projects.into(), events.into()))
}
```

Each implementation registers itself under its trait with `#[singleton(as = dyn ProjectRepository)]`. Switching
Postgres for something else is a new implementation and that one line. Tests replace a trait with
`app.swap_as(fake as Arc<dyn EventPublisher>)`.

## Database access

Entities declare their relations, and repositories go through them rather than joining tables by hand:

- `OrganizationEntity` and `UserEntity` are many-to-many through the `organization_members` join row, which holds the
  role; memberships change with `attach`, `update_join_row` and `detach`.
- An organization `has_many` customers, products, orders and projects; the dashboard counts through those relations.
- An order `belongs_to` its customer and `has_many` items; lists eager-load both with `.with(...)`.
- Order items are created through the order (`create!(order.items() { .. })`) inside `db::transaction`.

An entity declares only the relations the code uses. The foreign-key column itself (`organization_id`,
`customer_id`) is always a field: the framework requires it, and a `belongs_to` reads it to know what to load.

Every query is scoped to the actor's organization. An entity never leaves its repository and mapper: the rest of
the code only sees domain types.

## Errors

| Type | Means | Becomes |
| --- | --- | --- |
| A domain error (`ProductError`, …) implementing `DomainError` | A rule refused the change | A status from its `ErrorKind`, or a form error |
| `AccessError` | The role doesn't allow it | 403 |
| `Failure` | A repository or client failed | A reported 500 |

Services return `ServiceError`, which is one of the two. Controllers map it in one place,
`common/interfaces/filters/domain_error_filter.rs`:

- `rejection(error)` turns `NotFound`, `Forbidden`, `Conflict` and `Unprocessable` into 404, 403, 409 and 422.
- `invalid_on("field")` shows a rule beside a form field instead, so a taken SKU appears under the SKU input.

## Events

`EventPublisher` takes a topic and a payload. Services publish facts such as `order.placed`, `order.cancelled`
and `project.archived`. The current implementation sends them through the framework's event bus, where a listener
logs them. A queue- or broker-backed publisher can replace it without touching any module.

## Naming

Files are named for what they hold, with the layer as a suffix: `orders_service.rs`, `order_repository.rs`,
`order_postgres_repository.rs`, `orders_controller.rs`, `create_order_dto.rs`.

Controllers follow the framework's resource actions, which describe screens rather than database operations:

| Action | Route | Does |
| --- | --- | --- |
| `index` | `GET /orders` | List |
| `create` | `GET /orders/create` | Show the form for a new one |
| `store` | `POST /orders` | Save the new one |
| `show` | `GET /orders/{id}` | Show one |
| `edit` / `update` | `GET …/edit` / `PUT …` | Show the edit form / save the changes |
| `destroy` | `DELETE /orders/{id}` | Delete |

An operation that isn't one of these becomes a sub-resource with its own controller, such as
`order_statuses_controller::update` for `PUT /orders/{id}/status`, rather than a custom verb. Every controller
renders an Inertia page; a JSON API would sit beside them in `interfaces/controllers/v1/` and call the same services.

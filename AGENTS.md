# Laravel for Rust Application

A small multi-tenant CRM on Laravel for Rust, with an Inertia + React + TypeScript + Tailwind + shadcn/ui frontend.
Organizations are the tenants; users belong to them with a role. Business logic sits in the middle and knows
nothing about HTTP, Postgres or the framework; everything external is behind a trait it owns.

## Modules

| Module | Kind | Holds |
| --- | --- | --- |
| `organizations` | resource | Tenants, memberships, the `CurrentMember` extractor |
| `users` | resource | The signed-in person (`UserEntity` is the session guard's model) |
| `customers` | resource | Leads and customers, soft deleted |
| `products` | resource | The catalog, draft → active ↔ archived (never back to draft); only admins and owners change it |
| `orders` | resource | Orders with items whose name and price are copied from the product |
| `projects` | resource | Internal projects with a draft → active → archived lifecycle |
| `dashboard` | view | Read-only stats across the other modules |
| `events` | capability | `EventPublisher`; modules publish a topic and a payload and never learn who listens |
| `auth` | capability | Log in, register, log out on Laravel's session guard; interfaces only |

## The four layers

| Layer | Holds | Depends on |
| --- | --- | --- |
| `interfaces/` | Controllers, DTOs, extractors, their tests | `application/` |
| `application/` | Services, repository traits, mappers | `domain/` |
| `domain/` | The entity, its state, enums, errors, rules, maps | nothing |
| `infrastructure/` | Entities (`#[model]`), repository implementations, provider clients | `domain/`, implements `application/` traits |

`tests/architecture.rs` fails when `domain/` or `application/` mentions the framework, or when `domain/` reaches
into another layer. Fix the code, not the test.

```
src/
  app_module.rs                    application configuration, auth, routing, middleware
  common/
    domain/                        actor.rs, role.rs, permission.rs, maps/role_permissions.rs, errors/, page.rs
    application/errors/            ServiceError (a rejected rule or a failed repository) and Failure
    interfaces/                    filters/domain_error_filter.rs, middlewares/, responses/pagination.rs
    config/
    test_support.rs                Tenant: builds an organization and members for tests
  modules/<module>/
    mod.rs                         declares the layers
    <module>_module.rs             #[singleton] service wiring and pub fn routes()
    application/{mappers,repositories,services}/
    domain/{errors,maps,rules,tests}/
    infrastructure/database/{entities,repositories}/
    interfaces/controllers/{dtos,tests}/
  routes/web.rs                    calls each module's routes()
```

Name files for what they hold, with the layer as suffix: `orders_service.rs`, `order_repository.rs`,
`order_postgres_repository.rs`, `orders_controller.rs`, `create_order_dto.rs`. Tests sit in a `tests/` folder beside
the code they test, as `<file>_test.rs`. Controllers are all Inertia pages; a JSON API would sit beside them in
`interfaces/controllers/v1/`, calling the same services.

## Frontend layers

`resources/js` mirrors the backend:

```
lib/
  domain/        types, statuses and lifecycle labels per module (customer.ts, order.ts, status-transitions.ts)
  interfaces/    contracts the UI shares: list.ts, table.ts, select.ts, confirm.ts, form.ts, layout.ts,
                 pages.ts (each Inertia page's props, kept in step with the controller's `props!`)
  services/      routes.ts (every URL, built once), http-client.ts (Inertia visits), one class per module
                 (<module>-service.ts), and services.ts, the container that wires them
  utils/         format.ts
  utils.ts       shadcn's `cn`
components/      UI only: data-table, form-dialog, confirm-dialog, select-field, … and shadcn's ui/
hooks/           React glue over lib: useOrganization (permissions + routes), useServices, useListQuery, useTransition
layouts/ pages/  pages read props, call services, compose components
```

- Pages and components declare no types of their own; they import them from `lib/`.
- Services are classes that take their dependencies in the constructor (`HttpClient`, `Routes`, and any other
  service they call). `createServices` in `lib/services/services.ts` is the only place that builds them; pages get
  them from `useServices()`. Every write goes through one (`services.products.changeStatus(id, status)`), never an
  inline `router.put` with a hand-built URL.
- Lists use `DataTable`: columns declare their header, cell, alignment and whether they sort (sorting is server
  side, `?sort=&direction=`, against an allow-list per module); row actions sit behind the "⋯" menu, and
  `onRowClick` opens the record. Filters use `ListFilters`, which applies them as they change (no Filter button).
- Short forms open in `FormDialog`; every form ends with `FormActions`, which becomes the dialog footer (Cancel +
  primary) inside a dialog. Long forms, like a new order, get a page.
- Anything that deletes, removes, archives, cancels, finalizes or changes a role asks first through
  `useConfirm()` (one `ConfirmProvider` wraps the app). Status moves go through `useTransition`, which asks for
  the moves `lib/domain/status-transitions.ts` marks.

## Tenancy and access

- Every tenant route is `/orgs/{organization}/...`. A controller takes `CurrentMember`, which resolves the
  organization from the URL and the user's role in it, or answers 404 so outsiders can't tell it exists.
- Every service call takes `&Actor` and starts with `actor.authorize(Permission::...)?`. Authorization lives in the
  service, never only in a controller or the UI.
- Who may do what is one map: `common/domain/maps/role_permissions.rs`. Roles rank owner > admin > member >
  viewer. Only an owner grants, changes or removes the admin and owner roles, and nobody changes their own membership.
- Every repository query is scoped by `organization_id`. Shared props carry each membership's permissions so pages
  can hide what the server would refuse; hiding is a courtesy, not the check.

## Rules

- The domain owns its state: no setters, and every change goes through a method that can refuse. `create`
  validates a new one; `from_state` rehydrates a stored one and only mappers call it.
- A service takes its repositories and clients as `Arc<dyn Trait>`. Inside each operation: the actor is authorized,
  the domain decides, the repository records, the publisher announces. There are no use cases.
- Controllers are thin: extract a DTO and `CurrentMember`, call the service, map its errors with `rejection` or
  `invalid_on("field")`, render or redirect. DTOs exist only in `interfaces/`.
- Repositories return domain types. An entity never leaves its repository and mapper.
- Entities declare their relations (`#[belongs_to]`, `#[has_many]`, `#[belongs_to_many]` with a `#[join_row]`), and
  repositories use them: eager load with `.with(...)`, create children through the relation
  (`create!(order.items() { .. })`), count through it (`organization.orders()...count()`), and manage many-to-many
  rows with `attach`, `update_join_row` and `detach`. Never join tables by hand, and declare only relations the code uses. A `belongs_to` needs its foreign-key
  field (`organization_id`) on the struct; the framework requires it. Entity names end in `Entity`, so
  `has_many` and `belongs_to_many` always name their keys (`foreign_key = "organization_id"`).
- Writes that span tables run in `db::transaction`.
- Errors: a broken rule is a domain error implementing `DomainError` with an `ErrorKind`; a failed repository
  returns `Failure`; services return `ServiceError`, one of the two.

## Docs

`README.md` and `docs/` describe the app for people: architecture, tenancy and access, domain rules, frontend,
development, scaling and decisions. Update the matching page when a change alters what it says, and regenerate the
images with `node scripts/capture-screenshots.mjs` (on freshly seeded data) when the UI changes.

## Commands

- Start Postgres (port 54871): `docker compose up -d`
- Reset and seed demo data: `cargo run -- migrate:fresh --force --seed` (accounts are listed in `database/seeders/mod.rs`)
- Run the app (port 8471): `npm run dev`, or `npm run build` then `cargo run`
- Run tests: `cargo test` (filter by name, e.g. `cargo test orders`)
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Add a shadcn component: `npx shadcn@latest add <name>` (Base UI primitives; compose with `render={...}`, not `asChild`)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust
  frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed
  `laravel-rust` version.
- The bundled skills describe the framework's default layout (`src/http/handlers/`, `src/models/`, queries in
  handlers). This application does not use it: follow the layers above, and use the skills for framework APIs only.
- A new module copies an existing one of the same kind. Migrations stay flat in `database/migrations/`; Inertia pages
  stay in `resources/js/pages/`, shared pieces in `resources/js/components/`, layouts in `resources/js/layouts/`.
- Keep controllers resource-oriented (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an
  operation doesn't fit, add a sub-resource controller (`order_statuses_controller::update`), not a custom verb.
- Write expressive, direct, idiomatic Rust. Use comments sparingly—only for a non-obvious *why*.
- Test domain rules and services in memory, with fake repositories. Test controllers over HTTP against Postgres with
  `Tenant` from `common/test_support.rs`, swapping a trait with `app.swap_as(fake as Arc<dyn Trait>)` when a test must
  observe it. Every module with writes has a test that a viewer is refused and one that another tenant can't see it.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.

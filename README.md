# Laravel Rust CRM

A small multi-tenant CRM built on [Laravel for Rust](https://laravel.com/rust/docs), with an Inertia + React +
TypeScript frontend on Tailwind CSS and shadcn/ui.

Organizations are the tenants. People belong to them with a role, and the role decides what they can do with the
organization's customers, products, orders and projects. The business rules live in plain Rust, away from HTTP,
Postgres and the framework, and everything external sits behind a trait the application owns.

![Dashboard](docs/screenshots/03-dashboard.png)

## What it does

| Area | You can |
| --- | --- |
| **Organizations** | Create one and become its owner, switch between the ones you belong to |
| **Members** | Add people by email, change their role, remove them (sensitive changes ask first) |
| **Customers** | Track leads, active customers and churned ones; search, filter, sort, edit, delete |
| **Products** | Keep a catalog with SKUs and prices; draft → active ↔ archived, never back to draft |
| **Orders** | Take orders with line items whose prices are copied at the time; place, pay, fulfil or cancel |
| **Projects** | Run internal projects from draft to active to archived |
| **Dashboard** | See revenue this month and in total, open orders, customers and recent orders |

Every list sorts on the server, filters as you type and offers row actions behind a "⋯" menu. Short forms open in
dialogs. Anything that deletes, cancels, archives or changes a role asks for confirmation.

| | |
| --- | --- |
| ![Customers](docs/screenshots/04-customers.png) | ![Row actions](docs/screenshots/06-products-row-actions.png) |
| ![New product](docs/screenshots/07-product-dialog.png) | ![New order](docs/screenshots/09-order-create.png) |
| ![Confirming a role change](docs/screenshots/12-members-role-confirm.png) | ![What a viewer sees](docs/screenshots/13-viewer-products.png) |

All screenshots are in [docs/screenshots](docs/screenshots).

## Getting started

You need Rust 1.99 or newer, Node 22.18 or newer, and Docker.

```bash
cp .env.example .env
docker compose up -d                          # Postgres on port 54871
npm install
cargo run -- migrate:fresh --force --seed     # schema plus demo data
npm run dev                                   # app, queue worker and Vite together
```

Open http://localhost:8471. To run without Vite's dev server: `npm run build`, then `cargo run`.

### Demo accounts

The seeder creates two organizations. Every account's password is `password`.

| Email | Acme Inc. | Globex |
| --- | --- | --- |
| `owner@acme.test` | owner | viewer |
| `admin@acme.test` | admin | |
| `member@acme.test` | member | |
| `viewer@acme.test` | viewer | |
| `owner@globex.test` | | owner |

Log in as different roles to see what each may do. `owner@acme.test` belongs to both organizations, so it can
also show the organization switcher.

### Ports

The project avoids the default ports so it can run next to other local services.

| Service | Port | Set in |
| --- | --- | --- |
| App | 8471 | `SERVER_PORT` and `APP_URL` in `.env` |
| Postgres | 54871 | `docker-compose.yml` and `DATABASE_URL` |
| Vite dev server | 5829 | `vite.config.ts` |

## Checks

```bash
cargo test                       # domain rules, services in memory, HTTP tests against Postgres
cargo clippy --all-targets
cargo fmt --check
npm run types:check
npm run check                    # frontend lint and format
```

`tests/architecture.rs` fails the build if the domain or application layers start depending on the framework.

## Documentation

| Document | Covers |
| --- | --- |
| [Architecture](docs/architecture.md) | Modules, the four layers, request flow, errors, events, naming |
| [Tenancy and access](docs/tenancy-and-access.md) | Organizations, roles, the permission matrix, membership rules |
| [Domain](docs/domain.md) | Each module's rules and lifecycles |
| [Frontend](docs/frontend.md) | `lib/` layers, injected services, tables, dialogs, confirmations, theme |
| [Development](docs/development.md) | Setup, commands, tests, screenshots, adding a module |
| [Scaling](docs/scaling.md) | Running several instances, shared state, rate limiting, what to change at scale |
| [Decisions](docs/decisions.md) | The choices behind the current design and what they cost |

## License

MIT. See [LICENSE.md](LICENSE.md).

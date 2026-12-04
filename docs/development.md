# Development

## Requirements

- Rust 1.99 or newer
- Node 22.18 or newer
- Docker, for Postgres

## First run

```bash
cp .env.example .env
docker compose up -d                          # Postgres 17 on port 54871
npm install
cargo run -- migrate:fresh --force --seed     # schema plus demo data
npm run dev
```

`npm run dev` starts the app on http://localhost:8471, a queue worker and Vite on port 5829, and restarts the app
when Rust code or `.env` changes. Without Vite: `npm run build`, then `cargo run`.

The demo accounts are listed in the [README](../README.md#demo-accounts) and at the top of
`database/seeders/mod.rs`. The seeder builds its data through the application's own services, so it follows
every rule a user would.

## Commands

| Task | Command |
| --- | --- |
| Reset and seed the database | `cargo run -- migrate:fresh --force --seed` |
| Apply new migrations only | `cargo run -- migrate` |
| List routes | `cargo run -- route:list` |
| Run all tests | `cargo test` |
| Run some tests | `cargo test orders` |
| Lint Rust | `cargo clippy --all-targets` |
| Format Rust | `cargo fmt` |
| Type-check the frontend | `npm run types:check` |
| Lint and format the frontend | `npm run check` / `npm run check:fix` |
| Build the frontend | `npm run build` |
| Add a shadcn component | `npx shadcn@latest add <name>` |

If the `laravel` CLI is installed, `laravel <command>` works in place of `cargo run -- <command>`.

## Tests

There are three kinds, and each module has the ones it needs:

| Kind | Where | What it checks |
| --- | --- | --- |
| Domain | `domain/tests/` | Rules and lifecycles, in memory |
| Service | `application/services/tests/` | Services against in-memory repositories |
| Feature | `interfaces/controllers/tests/` | HTTP requests against Postgres, each test in its own database copy |

Feature tests build their data with `Tenant` from `src/common/test_support.rs`:

```rust
let acme = Tenant::create("Acme").await?;
let viewer = acme.member(Role::Viewer).await?;

app.post(acme.path("/customers"))
    .acting_as(&viewer)
    .form([("name", "Grace"), ("status", "lead")])
    .await
    .assert_forbidden();
```

Every module that writes has a test that a viewer is refused and one that another organization can't see its
records. `tests/architecture.rs` checks the layer rules described in [Architecture](architecture.md).

## Screenshots

The images in `docs/screenshots` come from `scripts/capture-screenshots.mjs`. It drives a headless Chrome with a
fresh temporary profile at 1440×900, so nothing from your own browser appears in them. It only reads: the forms it
fills in are never submitted.

```bash
cargo run -- migrate:fresh --force --seed    # the shots expect the demo data
cargo run &                                  # or npm run dev
node scripts/capture-screenshots.mjs         # writes docs/screenshots/*.png
```

Set `CHROME_PATH` when Chrome isn't in the default macOS location.

## Adding a module

1. Copy an existing module of the same kind: `projects` for a resource with a lifecycle, `customers` for plain
   data, `events` for a capability.
2. Write the domain first: the entity with private state, `create` and `from_state`, its errors with an
   `ErrorKind`, and its transitions map if it has statuses. Test it in `domain/tests/`.
3. Add the repository trait and criteria in `application/repositories/`, the service in `application/services/`,
   and a mapper.
4. Add a migration in `database/migrations/` (flat; the loader doesn't read subfolders), the `#[model]` entity with
   its relations, and the Postgres repository registered with `#[singleton(as = dyn YourRepository)]`.
5. Add DTOs and controllers in `interfaces/controllers/`, the routes in `<module>_module.rs`, and call them from
   `src/routes/web.rs`.
6. If the module needs a new permission, add it to `common/domain/permission.rs` and the role map.
7. On the frontend: types in `lib/domain/`, page props in `lib/interfaces/pages.ts`, URLs in
   `lib/services/routes.ts`, a service class registered in `createServices`, then the pages.
8. Add feature tests, including a viewer refused and another tenant kept out.

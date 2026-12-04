# Decisions

The choices behind the current design, what each one costs, and what was considered instead.

## Structure

**Modules first, then layers, in one crate.** Each module is a folder with `domain/`, `application/`,
`infrastructure/` and `interfaces/` inside, the layout of a NestJS hexagonal template this project follows. A
layer-first split (a `domain` crate, an `application` crate) was tried first. It let the compiler enforce
framework-free code, but spread every feature across four places. The layer rule is now enforced by
`tests/architecture.rs` instead.

**Services hold the logic; there are no use cases.** A service authorizes, lets the domain decide, records through
repository traits and announces through the publisher. One class per write operation was considered and dropped
as ceremony for a project this size.

**Repository traits even with an ORM.** The framework's models could be queried straight from controllers. Keeping
them behind traits costs a mapper per module, and in return services test in memory, and storage can change
without touching the rules.

**Use the framework's relations.** Entities declare `belongs_to`, `has_many` and `belongs_to_many` with a join row.
Repositories eager-load, create children through their parent, and attach or detach memberships. An earlier version
joined tables by hand and was replaced.

## Tenancy and access

**The organization is in the URL.** `/orgs/{slug}/...` makes links shareable, lets one person work in two
organizations at once, and keeps every request explicit about its tenant. A session-held "current organization" was
the alternative.

**Outsiders get a 404, not a 403.** An organization's existence isn't revealed to people outside it.

**Authorization lives in services.** Controllers and pages may hide things, but the check that counts runs in the
service, so it covers every caller.

**One role-to-permission map.** Roles and permissions stay separate, so adding a permission or changing what a
role allows is one edit to `role_permissions.rs`. The UI gets each membership's permission list from the server
rather than keeping its own copy.

## Domain rules

**Prices are copied onto orders.** An order keeps the product name and unit price from the moment it was taken, so
editing or archiving a product never rewrites history.

**Products have a lifecycle, not an on/off flag.** Draft → active ↔ archived. A product can be prepared before
anyone can order it, and once on sale it can be retired but never returned to draft.

**Soft delete for customers and projects.** Deleted records leave lists but keep history intact. A deleted project
frees its name through a partial unique index.

**Events are facts, not commands.** `order.placed` or `project.archived` is published after the change is saved,
and the publisher doesn't know who listens.

## Interface

**Inertia pages, not a JSON API.** Controllers render React pages directly, which keeps one deployable app and
server-side validation without client-side duplication. A JSON API would sit beside them in
`interfaces/controllers/v1/` and call the same services.

**Resource-action names, with sub-resources for the rest.** Controllers use `index`, `create`, `store`, `show`,
`edit`, `update` and `destroy`. Status changes are their own small controllers (`order_statuses_controller`) rather
than custom verbs.

**Sorting and filtering on the server.** Lists are paginated, so sorting in the browser would only reorder one
page. Each module allows a fixed set of sortable fields.

**Dialogs for short forms, pages for long ones.** Creating customers, products and projects, editing products and
adding members happen in dialogs; an order's line items get a full page.

**Confirm what's hard to undo.** Deleting, removing, archiving, cancelling, fulfilling and role changes ask first
through one reusable modal. Moves forward don't, to keep everyday work quick.

**Frontend layers mirror the backend.** Types, contracts and services live in `lib/`. Services are classes with
their dependencies injected, built in one container, so pages never hand-build URLs or call the router directly.

**A brand colour instead of neutral grey.** The generated theme was entirely grey; an indigo primary, tinted
surfaces and per-status colours make state readable at a glance.

## Local environment

**Uncommon ports.** The app runs on 8471, Postgres on 54871 and Vite on 5829, so it doesn't collide with other
local projects using the defaults.

**No cloud services needed.** Sessions, cache, queue and rate limiting all use Postgres. Redis, a broker or object
storage can be added behind the existing traits and configuration when needed.

## Known limits

- Order numbers can collide under simultaneous creation in one organization; see [Scaling](scaling.md).
- There's no password reset, email verification or invitation email: members must already have an account.
- The dark palette exists, but there's no switch for it yet.
- There's no JSON API yet, only the Inertia interface.

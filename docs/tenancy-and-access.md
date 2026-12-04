# Tenancy and access

## Organizations are the tenants

Everything a customer, product, order or project belongs to hangs off an organization. A person can belong to
several organizations with a different role in each, and switches between them from the sidebar.

Every tenant route lives under `/orgs/{organization}/...`, where `{organization}` is the organization's slug. A
controller takes a `CurrentMember` argument, which:

1. requires a signed-in user,
2. finds the organization by its slug and the user's membership in it,
3. answers **404** when either is missing, so someone outside an organization can't tell it exists,
4. hands the controller an `Actor`: the user, the organization and the role.

Every service call takes that `Actor`, and every repository query is scoped to its organization. A record from
another organization is simply "not found".

## Roles and permissions

Roles rank owner > admin > member > viewer. What each may do is one map, in
`src/common/domain/maps/role_permissions.rs`:

| Permission | Owner | Admin | Member | Viewer |
| --- | :---: | :---: | :---: | :---: |
| View the workspace | ✓ | ✓ | ✓ | ✓ |
| Manage customers | ✓ | ✓ | ✓ | |
| Manage orders | ✓ | ✓ | ✓ | |
| Manage projects | ✓ | ✓ | ✓ | |
| Manage products | ✓ | ✓ | | |
| Manage members | ✓ | ✓ | | |

Every service operation starts with `actor.authorize(Permission::...)?`. Authorization lives in the service, so
it holds whatever calls the service: a page, a future JSON API, a seeder or a test.

The UI hides what a role can't do. Each membership in the shared page props carries its permission list, computed
on the server from the same map, so buttons and row actions disappear for a viewer. Hiding is a courtesy, not the
check: opening a forbidden URL directly gets a 403 from the service.

![A viewer sees the catalog without any actions](screenshots/13-viewer-products.png)

![The server refuses what the role doesn't allow](screenshots/14-forbidden.png)

## Membership rules

These live in the `organizations` domain and its `MembersService`:

- You can only add someone who already has an account, by their email, and only once.
- Admins add, change and remove members and viewers. Only an owner grants, changes or removes the admin and
  owner roles.
- Nobody changes or removes their own membership.
- An organization always keeps at least one owner. With the rules above an owner can only be demoted by another
  owner, so this is a safety net the current rules never trip.

Changing a role or removing someone asks for confirmation first.

![Confirming a role change](screenshots/12-members-role-confirm.png)

## Authentication

The `auth` module uses the framework's session guard: register, log in (failed attempts are limited per email and
IP, see [Scaling](scaling.md#rate-limiting)) and log out. A new account starts with no organization and lands on the
organization picker, where it can create one and become its owner.

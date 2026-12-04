# Frontend

The UI is Inertia v3 with React 19, TypeScript, Tailwind CSS v4 and shadcn/ui on Base UI primitives. Pages are
rendered by Rust controllers (`inertia::render("Products/Index", props! { .. })`) and live in
`resources/js/pages/`, which is where the framework looks for them.

## Layers

`resources/js` is layered like the backend:

```
lib/
  domain/        types, statuses and lifecycle labels per module
                 (customer.ts, order.ts, organization.ts, status-transitions.ts, …)
  interfaces/    contracts the UI shares: list.ts, table.ts, select.ts, confirm.ts, form.ts, layout.ts,
                 components.ts, hooks.ts, services.ts, and pages.ts (each page's props)
  services/      routes.ts, http-client.ts, one service class per module, services.ts (the container)
  utils/         format.ts
  utils.ts       shadcn's `cn`
components/      UI only, plus shadcn's generated ui/
hooks/           React glue over lib: useOrganization, useServices, useListQuery, useTransition
layouts/         app-layout (sidebar) and auth-layout (card)
pages/           read props, call services, compose components
types/           the Inertia shared-props declaration
```

Pages and components declare no types of their own; they import them from `lib/`. `pages.ts` mirrors what each
controller passes to `props!`, so the two are kept in step.

## Services

Services are classes that take their dependencies in the constructor:

```ts
export class ProductsService {
    constructor(
        private readonly http: HttpClient,
        private readonly routes: Routes,
    ) {}

    changeStatus(id: string, status: ProductStatus): void {
        this.http.put(this.routes.products.status(id), { status });
    }
}
```

- `HttpClient` wraps Inertia's router. It's the only place that calls it, so the server's redirects, validation
  errors and flash messages always land on the page.
- `routes(organization)` builds every URL once, mirroring the server's route files.
- `createServices(routes)` in `lib/services/services.ts` is the only place that builds services. It creates one
  `HttpClient` and passes it to each. A service that needs another receives it as a constructor parameter and is
  built after it there.
- Pages reach them with `useServices()`, which builds them once per organization:
  `services.members.changeRole(userId, role)`.

## Lists

Every list uses `DataTable`, driven by column definitions:

```ts
const columns: Column<Product>[] = [
    { id: 'name', header: 'Name', sortable: true, cell: (product) => product.name },
    { id: 'price', header: 'Price', sortable: true, align: 'right', cell: (product) => formatMoney(product.priceCents) },
];
```

- **Sorting** happens on the server, so it holds across pages. Headers toggle ascending and descending
  (`?sort=price&direction=asc`), and each module only accepts its own sortable fields; an unknown field falls back
  to the default order.
- **Row actions** sit behind a "⋯" menu that appears on hover or keyboard focus, and only offer what the role and
  the record's status allow. Clicking anywhere else on a row opens it (for products, the edit dialog).
- **Filters** (`ListFilters`) apply as you change them: search after a short pause while typing, status on
  selection, with Clear when any are set.

![A list with filters and sortable columns](screenshots/04-customers.png)

## Forms and dialogs

Short forms open in a `FormDialog`: the new customer, product and project forms, editing a product, and adding a
member. Validation errors stay inside the dialog, and it closes once the server accepts the form. `FormActions`
renders a form's buttons: inside a dialog they become its footer, with Cancel beside the primary button.

The new-order form needs room for its line items, so it's a page of its own.

![A form in a dialog](screenshots/07-product-dialog.png)

## Confirmations

`useConfirm()` asks before anything sensitive, and resolves to `true` only when the user agrees:

```ts
const confirmed = await confirm({
    title: `Remove ${member.name}?`,
    description: 'They lose access to this organization right away.',
    confirmLabel: 'Remove',
    destructive: true,
});
```

One `ConfirmProvider` wraps the whole app. It guards deleting, removing, archiving, cancelling, fulfilling and role
changes. Status moves go through `useTransition`, which asks only for the moves marked in
`lib/domain/status-transitions.ts`; moving forward, like placing an order, doesn't ask.

## Look and feel

The theme is in `resources/css/app.css`: an indigo brand colour for primary actions, focus rings and charts, with
faint indigo tints on backgrounds, borders and the sidebar. A matching dark palette is defined, with no switch for it yet. Status badges have one
colour per state, and the dashboard figures use the chart colours.

New components come from shadcn: `npx shadcn@latest add <name>`. They use Base UI, so components compose with a
`render={...}` prop rather than `asChild`.

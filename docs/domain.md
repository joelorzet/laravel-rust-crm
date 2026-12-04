# Domain

The rules below live in each module's `domain/` folder and are enforced there, whatever calls them. An entity has
no setters: every change goes through a method that can refuse, and a refused change comes back as a domain error.
Allowed status moves are written once, in each module's `domain/maps/status_transitions.rs`.

## Customers

| Rule | Detail |
| --- | --- |
| A name is required | Leading and trailing spaces are trimmed |
| An email, when given, must look like one | It's stored in lowercase |
| Blank optional fields are stored as no value | Company, phone and notes |
| Status is free to change | `lead`, `active` or `churned` |
| Deleting is soft | The customer leaves lists and search; orders already taken keep their name |

## Products

```mermaid
stateDiagram-v2
    [*] --> draft
    draft --> active: Activate
    active --> archived: Archive
    archived --> active: Activate
```

| Rule | Detail |
| --- | --- |
| A new product is a draft | Nobody can order it until it's activated |
| Once active, it never returns to draft | It can only be archived and reactivated |
| Only active products can be ordered | The order form only offers them, and the service refuses the rest |
| SKUs use letters, digits and dashes | Stored in capitals, unique within the organization |
| A price can't be negative | Stored in cents |
| Editing a product only affects new orders | Orders copy the name and price when they're taken |
| Only admins and owners change the catalog | See [Tenancy and access](tenancy-and-access.md) |

![Row actions only offer the moves the domain allows](screenshots/06-products-row-actions.png)

## Orders

```mermaid
stateDiagram-v2
    [*] --> draft
    draft --> placed: Place order
    draft --> cancelled: Cancel order
    placed --> paid: Mark as paid
    placed --> cancelled: Cancel order
    paid --> fulfilled: Mark as fulfilled
    fulfilled --> [*]
    cancelled --> [*]
```

| Rule | Detail |
| --- | --- |
| An order is for a customer of the same organization | Anyone else's is refused |
| It needs at least one item, each with a quantity of 1 or more | |
| Each item copies the product's name and current price | A later price change never alters an order already taken |
| The total is the sum of the items | Kept on the order for lists and reports |
| Numbers count up per organization, starting at 1001 | Saved together with the items in one transaction |
| Fulfilled and cancelled orders are final | Fulfilling and cancelling ask for confirmation |
| Each move after draft announces itself | `order.placed`, `order.paid`, `order.fulfilled`, `order.cancelled` |

![A new order, priced as it's written](screenshots/09-order-create.png)

## Projects

```mermaid
stateDiagram-v2
    [*] --> draft
    draft --> active: Activate
    active --> archived: Archive
    archived --> active: Activate
```

| Rule | Detail |
| --- | --- |
| A name is required and unique within the organization | Among projects that haven't been deleted |
| Deleting is soft and frees the name | A new project may reuse it |
| Archiving asks for confirmation and announces itself | `project.archived` |
| Every member sees every project | Members and up may create and change them |

## Dashboard

| Figure | Counts |
| --- | --- |
| Revenue this month | Totals of paid and fulfilled orders created since the first of the month |
| Revenue all time | The same, without the date limit |
| Open orders | Placed or paid, not yet fulfilled |
| Customers | All of them, and how many are still leads |
| Active projects | Projects in the active status, plus how many products are on sale |
| Recent orders | The latest five, newest first |

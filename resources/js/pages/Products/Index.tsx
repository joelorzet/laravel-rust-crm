import { Archive, CirclePlay, Package, Pencil, Plus } from 'lucide-react';
import { useState } from 'react';

import { DataTable } from '@/components/data-table';
import { EmptyState } from '@/components/empty-state';
import { ListFilters } from '@/components/list-filters';
import { FormDialog } from '@/components/form-dialog';
import { PageHeader } from '@/components/page-header';
import { PaginationNav } from '@/components/pagination-nav';
import { ProductForm } from '@/components/products/product-form';

import { StatusBadge } from '@/components/status-badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';

import { useListQuery } from '@/hooks/use-list-query';
import { useOrganization } from '@/hooks/use-organization';
import { useServices } from '@/hooks/use-services';
import { useTransition } from '@/hooks/use-transition';
import AppLayout from '@/layouts/app-layout';
import type { Product } from '@/lib/domain/product';
import { transitionTo } from '@/lib/domain/status-transitions';
import type { ProductsIndexProps } from '@/lib/interfaces/pages';
import type { Column, RowAction } from '@/lib/interfaces/table';
import { formatMoney } from '@/lib/utils/format';

export default function Index({ products, pagination, filters, statuses }: ProductsIndexProps) {
    const { organization, can, routes } = useOrganization();
    const services = useServices();
    const { sort, sortBy, filterBy } = useListQuery(routes.products.index, filters);
    const transition = useTransition();
    const [editing, setEditing] = useState<Product | null>(null);
    const editable = can('manage_products');

    const columns: Column<Product>[] = [
        {
            id: 'name',
            header: 'Name',
            sortable: true,
            cell: (product) => <span className="font-medium">{product.name}</span>,
        },
        {
            id: 'sku',
            header: 'SKU',
            sortable: true,
            cell: (product) => <span className="font-mono text-xs text-muted-foreground">{product.sku}</span>,
        },
        { id: 'status', header: 'Status', sortable: true, cell: (product) => <StatusBadge status={product.status} /> },
        {
            id: 'price',
            header: 'Price',
            sortable: true,
            align: 'right',
            cell: (product) => formatMoney(product.priceCents),
        },
    ];

    const actions = (product: Product): RowAction<Product>[] => [
        { label: 'Edit', icon: Pencil, onSelect: setEditing },
        ...product.nextStatuses.map((status) => {
            const { label, destructive } = transitionTo(status, product.name);

            return {
                label,
                destructive,
                separated: destructive,
                icon: status === 'archived' ? Archive : CirclePlay,
                onSelect: () =>
                    transition(status, product.name, () => services.products.changeStatus(product.id, status)),
            };
        }),
    ];

    return (
        <AppLayout
            title="Products"
            breadcrumbs={[{ title: organization?.name ?? '', href: routes.dashboard }, { title: 'Products' }]}
        >
            <PageHeader
                title="Products"
                description={
                    editable
                        ? 'New products start as drafts. Activate one to put it on sale; archive it to retire it.'
                        : 'Your catalog. Only admins can change it.'
                }
                actions={
                    editable && (
                        <FormDialog
                            title="New product"
                            description="It starts as a draft, so nobody can order it until you activate it."
                            trigger={
                                <Button>
                                    <Plus /> New product
                                </Button>
                            }
                        >
                            {(close) => (
                                <ProductForm
                                    action={routes.products.index}
                                    method="post"
                                    submit="Add product"
                                    onSuccess={close}
                                />
                            )}
                        </FormDialog>
                    )
                }
            />

            <ListFilters
                filters={filters}
                onChange={filterBy}
                searchPlaceholder="Search name or SKU"
                statuses={statuses}
            />

            {products.length === 0 ? (
                <EmptyState icon={Package} title="No products found" description="Add the things you sell." />
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <DataTable
                            columns={columns}
                            rows={products}
                            rowKey={(product) => product.id}
                            sort={sort}
                            onSort={sortBy}
                            actions={editable ? actions : undefined}
                            onRowClick={editable ? setEditing : undefined}
                        />
                    </CardContent>
                </Card>
            )}

            <PaginationNav pagination={pagination} path={routes.products.index} filters={filters} />

            {editing && (
                <FormDialog
                    title={`Edit ${editing.name}`}
                    description="Changes apply to new orders only."
                    open
                    onOpenChange={(open) => !open && setEditing(null)}
                >
                    {() => (
                        <ProductForm
                            action={routes.products.show(editing.id)}
                            method="put"
                            product={editing}
                            submit="Save changes"
                            onSuccess={() => setEditing(null)}
                        />
                    )}
                </FormDialog>
            )}
        </AppLayout>
    );
}

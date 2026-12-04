import { Link } from '@inertiajs/react';
import { Ban, CheckCircle2, ExternalLink, Plus, ShoppingCart } from 'lucide-react';

import { DataTable } from '@/components/data-table';
import { EmptyState } from '@/components/empty-state';
import { ListFilters } from '@/components/list-filters';
import { PageHeader } from '@/components/page-header';
import { PaginationNav } from '@/components/pagination-nav';

import { StatusBadge } from '@/components/status-badge';
import { buttonVariants } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { useListQuery } from '@/hooks/use-list-query';
import { useOrganization } from '@/hooks/use-organization';
import { useServices } from '@/hooks/use-services';
import { useTransition } from '@/hooks/use-transition';
import AppLayout from '@/layouts/app-layout';
import type { Order } from '@/lib/domain/order';
import { transitionTo } from '@/lib/domain/status-transitions';
import type { OrdersIndexProps } from '@/lib/interfaces/pages';
import type { Column, RowAction } from '@/lib/interfaces/table';
import { formatDate, formatMoney } from '@/lib/utils/format';

export default function Index({ orders, pagination, filters, statuses }: OrdersIndexProps) {
    const { organization, can, routes } = useOrganization();
    const services = useServices();
    const { sort, sortBy, filterBy } = useListQuery(routes.orders.index, filters);
    const transition = useTransition();
    const editable = can('manage_orders');

    const columns: Column<Order>[] = [
        {
            id: 'number',
            header: 'Order',
            sortable: true,
            cell: (order) => (
                <Link href={routes.orders.show(order.id)} className="font-medium hover:text-primary hover:underline">
                    #{order.number}
                </Link>
            ),
        },
        { id: 'customer', header: 'Customer', cell: (order) => order.customerName },
        {
            id: 'items',
            header: 'Items',
            cell: (order) => order.items.reduce((count, item) => count + item.quantity, 0),
            className: 'text-muted-foreground',
        },
        { id: 'status', header: 'Status', sortable: true, cell: (order) => <StatusBadge status={order.status} /> },
        {
            id: 'created_at',
            header: 'Date',
            sortable: true,
            cell: (order) => formatDate(order.createdAt),
            className: 'text-muted-foreground',
        },
        {
            id: 'total',
            header: 'Total',
            sortable: true,
            align: 'right',
            cell: (order) => formatMoney(order.totalCents),
        },
    ];

    const actions = (order: Order): RowAction<Order>[] => [
        { label: 'Open', icon: ExternalLink, onSelect: () => services.navigation.open(routes.orders.show(order.id)) },
        ...(editable
            ? order.nextStatuses.map((status) => {
                  const subject = `order #${order.number}`;
                  const { label, destructive } = transitionTo(status, subject);

                  return {
                      label,
                      destructive,
                      separated: destructive,
                      icon: status === 'cancelled' ? Ban : CheckCircle2,
                      onSelect: () => transition(status, subject, () => services.orders.changeStatus(order.id, status)),
                  };
              })
            : []),
    ];

    return (
        <AppLayout
            title="Orders"
            breadcrumbs={[{ title: organization?.name ?? '', href: routes.dashboard }, { title: 'Orders' }]}
        >
            <PageHeader
                title="Orders"
                description="Draft, place, collect payment, fulfil."
                actions={
                    editable && (
                        <Link href={routes.orders.create} className={buttonVariants()}>
                            <Plus /> New order
                        </Link>
                    )
                }
            />

            <ListFilters filters={filters} onChange={filterBy} statuses={statuses} />

            {orders.length === 0 ? (
                <EmptyState
                    icon={ShoppingCart}
                    title="No orders found"
                    description="Take an order for one of your customers."
                />
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <DataTable
                            columns={columns}
                            rows={orders}
                            rowKey={(order) => order.id}
                            sort={sort}
                            onSort={sortBy}
                            actions={actions}
                            onRowClick={(order) => services.navigation.open(routes.orders.show(order.id))}
                        />
                    </CardContent>
                </Card>
            )}

            <PaginationNav pagination={pagination} path={routes.orders.index} filters={filters} />
        </AppLayout>
    );
}

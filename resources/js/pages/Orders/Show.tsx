import { usePage } from '@inertiajs/react';

import { DataTable } from '@/components/data-table';
import { PageHeader } from '@/components/page-header';
import { StatusBadge } from '@/components/status-badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { useOrganization } from '@/hooks/use-organization';
import { useServices } from '@/hooks/use-services';
import { useTransition } from '@/hooks/use-transition';
import AppLayout from '@/layouts/app-layout';
import type { OrderItem } from '@/lib/domain/order';
import { transitionTo } from '@/lib/domain/status-transitions';
import type { OrdersShowProps } from '@/lib/interfaces/pages';
import type { Column } from '@/lib/interfaces/table';
import { formatDate, formatMoney } from '@/lib/utils/format';

const columns: Column<OrderItem>[] = [
    { id: 'product', header: 'Product', cell: (item) => <span className="font-medium">{item.productName}</span> },
    { id: 'unit_price', header: 'Unit price', align: 'right', cell: (item) => formatMoney(item.unitPriceCents) },
    { id: 'quantity', header: 'Quantity', align: 'right', cell: (item) => item.quantity },
    { id: 'subtotal', header: 'Subtotal', align: 'right', cell: (item) => formatMoney(item.subtotalCents) },
];

export default function Show({ order }: OrdersShowProps) {
    const { organization, can, routes } = useOrganization();
    const services = useServices();
    const { errors } = usePage().props;
    const transition = useTransition();
    const subject = `order #${order.number}`;

    return (
        <AppLayout
            title={`Order #${order.number}`}
            breadcrumbs={[
                { title: organization?.name ?? '', href: routes.dashboard },
                { title: 'Orders', href: routes.orders.index },
                { title: `#${order.number}` },
            ]}
        >
            <PageHeader
                title={
                    <span className="flex items-center gap-3">
                        Order #{order.number} <StatusBadge status={order.status} />
                    </span>
                }
                description={`For ${order.customerName} · ${formatDate(order.createdAt)}`}
                actions={
                    can('manage_orders') &&
                    order.nextStatuses.map((status) => {
                        const { label, destructive } = transitionTo(status, subject);

                        return (
                            <Button
                                key={status}
                                variant={destructive ? 'destructive' : 'default'}
                                onClick={() =>
                                    transition(status, subject, () => services.orders.changeStatus(order.id, status))
                                }
                            >
                                {label}
                            </Button>
                        );
                    })
                }
            />
            {typeof errors?.status === 'string' && <p className="text-sm text-destructive">{errors.status}</p>}

            <Card>
                <CardHeader>
                    <CardTitle>Items</CardTitle>
                    <CardDescription>Prices as they were when the order was taken.</CardDescription>
                </CardHeader>
                <CardContent className="px-0">
                    <DataTable columns={columns} rows={order.items} rowKey={(item) => item.productId} />
                </CardContent>
                <CardFooter className="justify-between border-t">
                    <span className="text-sm text-muted-foreground">Total</span>
                    <span className="text-lg font-semibold tabular-nums">{formatMoney(order.totalCents)}</span>
                </CardFooter>
            </Card>
        </AppLayout>
    );
}

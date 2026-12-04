import { Link } from '@inertiajs/react';
import { DollarSign, FolderKanban, ShoppingCart, Users } from 'lucide-react';

import { DataTable } from '@/components/data-table';
import { EmptyState } from '@/components/empty-state';
import { PageHeader } from '@/components/page-header';
import { StatCard } from '@/components/stat-card';
import { StatusBadge } from '@/components/status-badge';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useOrganization } from '@/hooks/use-organization';
import AppLayout from '@/layouts/app-layout';
import type { Order } from '@/lib/domain/order';
import type { DashboardProps } from '@/lib/interfaces/pages';
import type { Column } from '@/lib/interfaces/table';
import { formatDate, formatMoney } from '@/lib/utils/format';

export default function Dashboard({ stats, recentOrders }: DashboardProps) {
    const { organization, routes } = useOrganization();

    const columns: Column<Order>[] = [
        {
            id: 'number',
            header: 'Order',
            cell: (order) => (
                <Link href={routes.orders.show(order.id)} className="font-medium hover:text-primary hover:underline">
                    #{order.number}
                </Link>
            ),
        },
        { id: 'customer', header: 'Customer', cell: (order) => order.customerName },
        { id: 'status', header: 'Status', cell: (order) => <StatusBadge status={order.status} /> },
        {
            id: 'date',
            header: 'Date',
            cell: (order) => formatDate(order.createdAt),
            className: 'text-muted-foreground',
        },
        { id: 'total', header: 'Total', align: 'right', cell: (order) => formatMoney(order.totalCents) },
    ];

    return (
        <AppLayout title="Dashboard" breadcrumbs={[{ title: organization?.name ?? '' }, { title: 'Dashboard' }]}>
            <PageHeader
                title="Dashboard"
                description={`What's happening at ${organization?.name ?? 'your organization'}.`}
            />

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard
                    title="Revenue this month"
                    value={formatMoney(stats.revenueThisMonthCents)}
                    hint={`${formatMoney(stats.revenueTotalCents)} all time`}
                    icon={DollarSign}
                    tone="bg-chart-2/15 text-chart-2"
                />
                <StatCard
                    title="Open orders"
                    value={stats.openOrders}
                    hint="Placed or paid, not yet fulfilled"
                    icon={ShoppingCart}
                    tone="bg-chart-1/15 text-chart-1"
                />
                <StatCard
                    title="Customers"
                    value={stats.customers}
                    hint={`${stats.leads} still leads`}
                    icon={Users}
                    tone="bg-chart-3/20 text-chart-3"
                />
                <StatCard
                    title="Active projects"
                    value={stats.activeProjects}
                    hint={`${stats.activeProducts} products on sale`}
                    icon={FolderKanban}
                    tone="bg-chart-5/15 text-chart-5"
                />
            </div>

            <Card>
                <CardHeader>
                    <CardTitle>Recent orders</CardTitle>
                    <CardDescription>The latest five, newest first.</CardDescription>
                </CardHeader>
                <CardContent className="px-0">
                    {recentOrders.length === 0 ? (
                        <div className="px-6">
                            <EmptyState
                                icon={ShoppingCart}
                                title="No orders yet"
                                description="Orders you take will show up here."
                            />
                        </div>
                    ) : (
                        <DataTable columns={columns} rows={recentOrders} rowKey={(order) => order.id} />
                    )}
                </CardContent>
            </Card>
        </AppLayout>
    );
}

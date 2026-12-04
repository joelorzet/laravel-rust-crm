import { Link } from '@inertiajs/react';
import { ExternalLink, Plus, Trash2, Users } from 'lucide-react';

import { useConfirm } from '@/components/confirm-dialog';
import { CustomerForm } from '@/components/customers/customer-form';
import { DataTable } from '@/components/data-table';
import { EmptyState } from '@/components/empty-state';
import { ListFilters } from '@/components/list-filters';
import { FormDialog } from '@/components/form-dialog';
import { PageHeader } from '@/components/page-header';
import { PaginationNav } from '@/components/pagination-nav';

import { StatusBadge } from '@/components/status-badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';

import { useListQuery } from '@/hooks/use-list-query';
import { useOrganization } from '@/hooks/use-organization';
import { useServices } from '@/hooks/use-services';
import AppLayout from '@/layouts/app-layout';
import type { Customer } from '@/lib/domain/customer';
import type { CustomersIndexProps } from '@/lib/interfaces/pages';
import type { Column, RowAction } from '@/lib/interfaces/table';
import { formatDate } from '@/lib/utils/format';

export default function Index({ customers, pagination, filters, statuses }: CustomersIndexProps) {
    const { organization, can, routes } = useOrganization();
    const services = useServices();
    const { sort, sortBy, filterBy } = useListQuery(routes.customers.index, filters);
    const confirm = useConfirm();
    const editable = can('manage_customers');

    const columns: Column<Customer>[] = [
        {
            id: 'name',
            header: 'Name',
            sortable: true,
            cell: (customer) => (
                <Link
                    href={routes.customers.show(customer.id)}
                    className="font-medium hover:text-primary hover:underline"
                >
                    {customer.name}
                </Link>
            ),
        },
        {
            id: 'company',
            header: 'Company',
            sortable: true,
            cell: (customer) => customer.company ?? '—',
            className: 'text-muted-foreground',
        },
        { id: 'email', header: 'Email', cell: (customer) => customer.email ?? '—', className: 'text-muted-foreground' },
        {
            id: 'status',
            header: 'Status',
            sortable: true,
            cell: (customer) => <StatusBadge status={customer.status} />,
        },
        {
            id: 'created_at',
            header: 'Added',
            sortable: true,
            align: 'right',
            cell: (customer) => formatDate(customer.createdAt),
            className: 'text-muted-foreground',
        },
    ];

    const remove = async (customer: Customer) => {
        const confirmed = await confirm({
            title: `Delete ${customer.name}?`,
            description: 'They disappear from lists and search. Orders already taken keep their name.',
            confirmLabel: 'Delete customer',
            destructive: true,
        });

        if (confirmed) {
            services.customers.remove(customer.id);
        }
    };

    const actions = (customer: Customer): RowAction<Customer>[] => [
        {
            label: 'Open',
            icon: ExternalLink,
            onSelect: () => services.navigation.open(routes.customers.show(customer.id)),
        },
        ...(editable ? [{ label: 'Delete', icon: Trash2, destructive: true, separated: true, onSelect: remove }] : []),
    ];

    return (
        <AppLayout
            title="Customers"
            breadcrumbs={[{ title: organization?.name ?? '', href: routes.dashboard }, { title: 'Customers' }]}
        >
            <PageHeader
                title="Customers"
                description="Leads you're working and the people who buy from you."
                actions={
                    editable && (
                        <FormDialog
                            title="New customer"
                            description="Start them as a lead; move them to active once they buy."
                            className="sm:max-w-2xl"
                            trigger={
                                <Button>
                                    <Plus /> New customer
                                </Button>
                            }
                        >
                            {(close) => (
                                <CustomerForm
                                    action={routes.customers.index}
                                    method="post"
                                    statuses={statuses}
                                    submit="Add customer"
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
                searchPlaceholder="Search name, email or company"
                statuses={statuses}
            />

            {customers.length === 0 ? (
                <EmptyState icon={Users} title="No customers found" description="Add one, or loosen the filters." />
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <DataTable
                            columns={columns}
                            rows={customers}
                            rowKey={(customer) => customer.id}
                            sort={sort}
                            onSort={sortBy}
                            actions={actions}
                            onRowClick={(customer) => services.navigation.open(routes.customers.show(customer.id))}
                        />
                    </CardContent>
                </Card>
            )}

            <PaginationNav pagination={pagination} path={routes.customers.index} filters={filters} />
        </AppLayout>
    );
}

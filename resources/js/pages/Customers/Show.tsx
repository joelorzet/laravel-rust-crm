import { Trash2 } from 'lucide-react';

import { ConfirmButton } from '@/components/confirm-button';
import { CustomerForm } from '@/components/customers/customer-form';
import { PageHeader } from '@/components/page-header';
import { StatusBadge } from '@/components/status-badge';
import { Card, CardContent } from '@/components/ui/card';
import { useOrganization } from '@/hooks/use-organization';
import { useServices } from '@/hooks/use-services';
import AppLayout from '@/layouts/app-layout';
import type { CustomersShowProps } from '@/lib/interfaces/pages';
import { formatDate } from '@/lib/utils/format';

export default function Show({ customer, statuses }: CustomersShowProps) {
    const { organization, can, routes } = useOrganization();
    const services = useServices();
    const editable = can('manage_customers');

    return (
        <AppLayout
            title={customer.name}
            breadcrumbs={[
                { title: organization?.name ?? '', href: routes.dashboard },
                { title: 'Customers', href: routes.customers.index },
                { title: customer.name },
            ]}
        >
            <PageHeader
                title={
                    <span className="flex items-center gap-3">
                        {customer.name} <StatusBadge status={customer.status} />
                    </span>
                }
                description={`Customer since ${formatDate(customer.createdAt)}`}
                actions={
                    editable && (
                        <ConfirmButton
                            confirm={{
                                title: `Delete ${customer.name}?`,
                                description:
                                    'They disappear from lists and search. Orders already taken keep their name.',
                                confirmLabel: 'Delete customer',
                                destructive: true,
                            }}
                            onConfirm={() => services.customers.remove(customer.id)}
                        >
                            <Trash2 /> Delete
                        </ConfirmButton>
                    )
                }
            />
            <Card>
                <CardContent>
                    <CustomerForm
                        action={routes.customers.show(customer.id)}
                        method="put"
                        statuses={statuses}
                        customer={customer}
                        submit="Save changes"
                        disabled={!editable}
                    />
                </CardContent>
            </Card>
        </AppLayout>
    );
}

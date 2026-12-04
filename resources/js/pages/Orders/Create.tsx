import { Link, useForm } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import type { FormEvent } from 'react';

import { PageHeader } from '@/components/page-header';
import { SelectField } from '@/components/select-field';
import { Button, buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useOrganization } from '@/hooks/use-organization';
import AppLayout from '@/layouts/app-layout';
import type { NewOrder, OrderLine } from '@/lib/domain/order';
import type { OrdersCreateProps } from '@/lib/interfaces/pages';
import { formatMoney } from '@/lib/utils/format';

export default function Create({ customers, products }: OrdersCreateProps) {
    const { organization, routes } = useOrganization();
    const form = useForm<NewOrder>({
        customer_id: '',
        items: [{ product_id: '', quantity: 1 }],
    });
    const errors = form.errors as Record<string, string | undefined>;

    const priceOf = (id: string) => products.find((product) => product.id === id)?.priceCents ?? 0;
    const total = form.data.items.reduce((sum, line) => sum + priceOf(line.product_id) * line.quantity, 0);

    const setLine = (index: number, change: Partial<OrderLine>) =>
        form.setData(
            'items',
            form.data.items.map((line, at) => (at === index ? { ...line, ...change } : line)),
        );

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(routes.orders.index);
    };

    return (
        <AppLayout
            title="New order"
            breadcrumbs={[
                { title: organization?.name ?? '', href: routes.dashboard },
                { title: 'Orders', href: routes.orders.index },
                { title: 'New' },
            ]}
        >
            <PageHeader title="New order" description="It starts as a draft. Prices are copied from the catalog now." />

            {customers.length === 0 || products.length === 0 ? (
                <Card>
                    <CardHeader>
                        <CardTitle>Almost there</CardTitle>
                        <CardDescription>An order needs at least one customer and one product on sale.</CardDescription>
                    </CardHeader>
                    <CardFooter className="gap-2">
                        <Link href={routes.customers.index} className={buttonVariants({ variant: 'outline' })}>
                            Add a customer
                        </Link>
                        <Link href={routes.products.index} className={buttonVariants({ variant: 'outline' })}>
                            See products
                        </Link>
                    </CardFooter>
                </Card>
            ) : (
                <form onSubmit={submit} className="flex flex-col gap-6">
                    <Card>
                        <CardHeader>
                            <CardTitle>Customer</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <SelectField
                                name="customer_id"
                                placeholder="Choose a customer"
                                value={form.data.customer_id}
                                onValueChange={(value) => form.setData('customer_id', value)}
                                options={customers.map((customer) => ({ value: customer.id, label: customer.name }))}
                                error={errors.customer_id}
                                label="Bill to"
                                className="w-full md:w-80"
                            />
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Items</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-2">
                            <div className="hidden grid-cols-[1fr_7rem_6rem_7rem_2.25rem] gap-3 px-1 text-xs font-medium text-muted-foreground sm:grid">
                                <span>Product</span>
                                <span className="text-right">Unit price</span>
                                <span>Qty</span>
                                <span className="text-right">Subtotal</span>
                                <span className="sr-only">Remove</span>
                            </div>
                            {form.data.items.map((line, index) => {
                                const taken = form.data.items
                                    .filter((_, at) => at !== index)
                                    .map((other) => other.product_id);
                                const error = errors[`items.${index}.product_id`] ?? errors[`items.${index}.quantity`];

                                return (
                                    <div key={index} className="flex flex-col gap-1">
                                        <div className="grid grid-cols-[1fr_6rem_2.25rem] items-center gap-3 sm:grid-cols-[1fr_7rem_6rem_7rem_2.25rem]">
                                            <SelectField
                                                name={`items.${index}.product_id`}
                                                placeholder="Choose a product"
                                                value={line.product_id}
                                                onValueChange={(value) => setLine(index, { product_id: value })}
                                                options={products
                                                    .filter((product) => !taken.includes(product.id))
                                                    .map((product) => ({ value: product.id, label: product.name }))}
                                            />
                                            <span className="hidden text-right text-sm text-muted-foreground tabular-nums sm:block">
                                                {line.product_id ? formatMoney(priceOf(line.product_id)) : '—'}
                                            </span>
                                            <Input
                                                type="number"
                                                min={1}
                                                aria-label="Quantity"
                                                value={line.quantity}
                                                onChange={(event) =>
                                                    setLine(index, { quantity: Number(event.target.value) })
                                                }
                                            />
                                            <span className="hidden text-right text-sm font-medium tabular-nums sm:block">
                                                {formatMoney(priceOf(line.product_id) * line.quantity)}
                                            </span>
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="icon"
                                                aria-label="Remove item"
                                                className="text-muted-foreground hover:text-destructive"
                                                disabled={form.data.items.length === 1}
                                                onClick={() =>
                                                    form.setData(
                                                        'items',
                                                        form.data.items.filter((_, at) => at !== index),
                                                    )
                                                }
                                            >
                                                <Trash2 />
                                            </Button>
                                        </div>
                                        {error && <FieldError>{error}</FieldError>}
                                    </div>
                                );
                            })}
                            {errors.items && <FieldError>{errors.items}</FieldError>}
                            <div className="pt-1">
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="sm"
                                    disabled={form.data.items.length >= products.length}
                                    onClick={() =>
                                        form.setData('items', [...form.data.items, { product_id: '', quantity: 1 }])
                                    }
                                >
                                    <Plus /> Add item
                                </Button>
                            </div>
                        </CardContent>
                        <CardFooter className="justify-end gap-6 border-t">
                            <span className="text-sm text-muted-foreground">Total</span>
                            <span className="min-w-28 text-right text-lg font-semibold tabular-nums">
                                {formatMoney(total)}
                            </span>
                        </CardFooter>
                    </Card>

                    <div className="flex justify-end gap-2">
                        <Link href={routes.orders.index} className={buttonVariants({ variant: 'outline' })}>
                            Cancel
                        </Link>
                        <Button type="submit" disabled={form.processing || !form.data.customer_id}>
                            {form.processing ? 'Saving…' : 'Create draft order'}
                        </Button>
                    </div>
                </form>
            )}
        </AppLayout>
    );
}

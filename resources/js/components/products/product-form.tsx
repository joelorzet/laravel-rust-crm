import { Form } from '@inertiajs/react';

import { FormActions } from '@/components/form-actions';
import { FormField } from '@/components/form-field';
import { FieldGroup } from '@/components/ui/field';
import type { ProductFormProps } from '@/lib/interfaces/components';

export function ProductForm({ action, method, product, submit, onSuccess }: ProductFormProps) {
    return (
        <Form action={action} method={method} onSuccess={onSuccess}>
            {({ errors, processing }) => (
                <FieldGroup className="gap-5">
                    <FormField
                        label="Name"
                        name="name"
                        defaultValue={product?.name}
                        placeholder="Growth plan"
                        autoFocus
                        required
                        error={errors.name}
                    />
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField
                            label="SKU"
                            name="sku"
                            defaultValue={product?.sku}
                            placeholder="PLAN-GROW"
                            required
                            error={errors.sku}
                            description="Letters, digits, dashes"
                        />
                        <FormField
                            label="Price"
                            name="price"
                            type="number"
                            inputMode="decimal"
                            min="0"
                            step="0.01"
                            placeholder="0.00"
                            defaultValue={product ? (product.priceCents / 100).toFixed(2) : ''}
                            required
                            error={errors.price}
                            description="In US dollars"
                        />
                    </div>
                    <FormField
                        label="Description"
                        name="description"
                        multiline
                        rows={3}
                        placeholder="What the customer gets"
                        defaultValue={product?.description ?? ''}
                        error={errors.description}
                    />
                    <FormActions submit={submit} processing={processing} />
                </FieldGroup>
            )}
        </Form>
    );
}

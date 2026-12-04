import { Form } from '@inertiajs/react';

import { FormActions } from '@/components/form-actions';
import { FormField } from '@/components/form-field';
import { SelectField } from '@/components/select-field';
import { FieldGroup } from '@/components/ui/field';
import type { CustomerFormProps } from '@/lib/interfaces/components';
import { capitalize } from '@/lib/utils/format';

export function CustomerForm({
    action,
    method,
    statuses,
    customer,
    submit,
    disabled = false,
    onSuccess,
}: CustomerFormProps) {
    return (
        <Form action={action} method={method} onSuccess={onSuccess}>
            {({ errors, processing }) => (
                <FieldGroup className="gap-5">
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField
                            label="Name"
                            name="name"
                            defaultValue={customer?.name}
                            placeholder="Ada Lovelace"
                            autoFocus={!customer}
                            required
                            disabled={disabled}
                            error={errors.name}
                        />
                        <FormField
                            label="Company"
                            name="company"
                            defaultValue={customer?.company ?? ''}
                            placeholder="Analytical Engines"
                            disabled={disabled}
                            error={errors.company}
                        />
                        <FormField
                            label="Email"
                            name="email"
                            type="email"
                            defaultValue={customer?.email ?? ''}
                            placeholder="ada@example.com"
                            disabled={disabled}
                            error={errors.email}
                        />
                        <FormField
                            label="Phone"
                            name="phone"
                            type="tel"
                            defaultValue={customer?.phone ?? ''}
                            placeholder="+1 555 0100"
                            disabled={disabled}
                            error={errors.phone}
                        />
                        <SelectField
                            label="Status"
                            name="status"
                            defaultValue={customer?.status ?? 'lead'}
                            options={statuses.map((status) => ({ value: status, label: capitalize(status) }))}
                            error={errors.status}
                        />
                    </div>
                    <FormField
                        label="Notes"
                        name="notes"
                        multiline
                        rows={3}
                        placeholder="Anything the team should know"
                        defaultValue={customer?.notes ?? ''}
                        disabled={disabled}
                        error={errors.notes}
                    />
                    {!disabled && <FormActions submit={submit} processing={processing} />}
                </FieldGroup>
            )}
        </Form>
    );
}

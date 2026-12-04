import type { ComponentProps } from 'react';

import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import type { FormFieldProps } from '@/lib/interfaces/form';

/** A labelled input or textarea showing the server's validation error under it. */
export function FormField({ label, name, error, description, multiline, ...control }: FormFieldProps) {
    const id = `field-${name}`;
    const shared = { id, name, 'aria-invalid': Boolean(error) || undefined };

    return (
        <Field data-invalid={Boolean(error) || undefined}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            {multiline ? (
                <Textarea {...shared} {...(control as ComponentProps<typeof Textarea>)} />
            ) : (
                <Input {...shared} {...(control as ComponentProps<typeof Input>)} />
            )}
            {description && !error && <FieldDescription>{description}</FieldDescription>}
            {error && <FieldError>{error}</FieldError>}
        </Field>
    );
}

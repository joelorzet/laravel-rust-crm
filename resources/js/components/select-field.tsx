import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

import type { SelectFieldProps } from '@/lib/interfaces/components';

/** A select that submits with its form under `name`, or reports changes when controlled. */
export function SelectField({
    name,
    options,
    label,
    error,
    defaultValue,
    value,
    onValueChange,
    placeholder,
    className,
}: SelectFieldProps) {
    const id = `field-${name}`;
    const select = (
        <Select
            name={name}
            items={options}
            defaultValue={defaultValue}
            value={value}
            onValueChange={(next) => onValueChange?.(String(next ?? ''))}
        >
            <SelectTrigger id={id} className={className ?? 'w-full'} aria-invalid={Boolean(error) || undefined}>
                <SelectValue placeholder={placeholder} />
            </SelectTrigger>
            <SelectContent>
                {options.map((option) => (
                    <SelectItem key={option.value} value={option.value}>
                        {option.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );

    if (!label) {
        return select;
    }

    return (
        <Field data-invalid={Boolean(error) || undefined}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            {select}
            {error && <FieldError>{error}</FieldError>}
        </Field>
    );
}

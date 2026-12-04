import type { ComponentProps } from 'react';

import type { Input } from '@/components/ui/input';
import type { Textarea } from '@/components/ui/textarea';

/** A labelled field: an input, or a textarea when `multiline`. */
export type FormFieldProps = {
    label: string;
    name: string;
    error?: string;
    description?: string;
} & (({ multiline: true } & ComponentProps<typeof Textarea>) | ({ multiline?: false } & ComponentProps<typeof Input>));

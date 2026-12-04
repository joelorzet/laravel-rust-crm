import type { LucideIcon } from 'lucide-react';
import type { ReactElement, ReactNode } from 'react';

import type { Customer } from '@/lib/domain/customer';
import type { Product } from '@/lib/domain/product';
import type { Pagination } from '@/lib/interfaces/list';
import type { SelectOption } from '@/lib/interfaces/select';

/** Props of the shared components in `components/`. */
export interface FormDialogProps {
    trigger?: ReactElement;
    title: string;
    open?: boolean;
    onOpenChange?: (open: boolean) => void;
    description?: string;
    /** Receives `close`, which the form calls once the server accepts it. */
    children: (close: () => void) => ReactNode;
    className?: string;
}

export interface PaginationNavProps {
    pagination: Pagination;
    path: string;
    filters?: Record<string, string | null | undefined>;
}

export interface SelectFieldProps {
    name: string;
    options: SelectOption[];
    label?: string;
    error?: string;
    defaultValue?: string;
    value?: string;
    onValueChange?: (value: string) => void;
    placeholder?: string;
    className?: string;
}

export interface EmptyStateProps {
    icon: LucideIcon;
    title: string;
    description: string;
    action?: ReactNode;
}

export interface PageHeaderProps {
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
}

export interface StatusBadgeProps {
    status: string;
}

export interface StatCardProps {
    title: string;
    value: string | number;
    hint: string;
    icon: LucideIcon;
    /** Tailwind classes for the icon's tile, such as `bg-chart-2/15 text-chart-2`. */
    tone: string;
}

export interface ConfirmProviderProps {
    children: ReactNode;
}

export interface CustomerFormProps {
    action: string;
    method: 'post' | 'put';
    statuses: string[];
    customer?: Customer;
    submit: string;
    onSuccess?: () => void;
    disabled?: boolean;
}

export interface ProductFormProps {
    action: string;
    method: 'post' | 'put';
    product?: Product;
    submit: string;
    onSuccess?: () => void;
}

export interface FormActionsProps {
    submit: string;
    processing: boolean;
    /** Paints the submit button red, for forms that delete or take something away. */
    destructive?: boolean;
}

export interface ListFiltersProps {
    filters: Record<string, string | null | undefined>;
    onChange: (changes: Record<string, string | null>) => void;
    /** Shows a search box with this placeholder; omitted, the list has no search. */
    searchPlaceholder?: string;
    /** Shows a status select with these choices; omitted, the list has no status filter. */
    statuses?: string[];
}

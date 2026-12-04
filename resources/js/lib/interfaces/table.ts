import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import type { Sort, SortDirection } from '@/lib/interfaces/list';

export interface Column<T> {
    /** The field name the server sorts by, when `sortable`. */
    id: string;
    header: ReactNode;
    cell: (row: T) => ReactNode;
    sortable?: boolean;
    align?: 'left' | 'right';
    className?: string;
}

export interface RowAction<T> {
    label: string;
    icon?: LucideIcon;
    onSelect: (row: T) => void;
    destructive?: boolean;
    /** Draws a line above this action, to set apart the dangerous ones. */
    separated?: boolean;
}

export interface DataTableProps<T> {
    columns: Column<T>[];
    rows: T[];
    rowKey: (row: T) => string | number;
    sort?: Sort;
    onSort?: (field: string, direction: SortDirection) => void;
    actions?: (row: T) => RowAction<T>[];
    /** Opens the row when it's clicked anywhere other than a button, link or field inside it. */
    onRowClick?: (row: T) => void;
}

export interface SortButtonProps {
    label: ReactNode;
    direction: SortDirection | null;
    alignRight: boolean;
    onClick: () => void;
}

export interface RowActionsProps<T> {
    row: T;
    actions: RowAction<T>[];
}

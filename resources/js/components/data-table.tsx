import { ArrowDown, ArrowUp, ChevronsUpDown, MoreHorizontal } from 'lucide-react';
import { Fragment } from 'react';

import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import type { SortDirection } from '@/lib/interfaces/list';
import type { DataTableProps, RowActionsProps, SortButtonProps } from '@/lib/interfaces/table';
import { cn } from '@/lib/utils';

const INTERACTIVE = 'a, button, input, select, textarea, [role="combobox"], [role="menu"], [role="menuitem"]';

/**
 * A table driven by column definitions. Sortable headers toggle ascending and descending; each row
 * may offer actions behind a "⋯" menu that appears on hover or focus.
 */
export function DataTable<T>({ columns, rows, rowKey, sort, onSort, actions, onRowClick }: DataTableProps<T>) {
    const toggle = (field: string) => {
        const direction: SortDirection = sort?.field === field && sort.direction === 'asc' ? 'desc' : 'asc';
        onSort?.(field, direction);
    };
    const edge = (index: number) => cn(index === 0 && 'pl-6', !actions && index === columns.length - 1 && 'pr-6');

    return (
        <Table>
            <TableHeader className="bg-muted/50">
                <TableRow className="hover:bg-transparent">
                    {columns.map((column, index) => (
                        <TableHead
                            key={column.id}
                            className={cn(
                                'h-11 text-xs font-medium text-muted-foreground',
                                column.align === 'right' && 'text-right',
                                edge(index),
                                column.className,
                            )}
                        >
                            {column.sortable && onSort ? (
                                <SortButton
                                    label={column.header}
                                    direction={sort?.field === column.id ? sort.direction : null}
                                    alignRight={column.align === 'right'}
                                    onClick={() => toggle(column.id)}
                                />
                            ) : (
                                column.header
                            )}
                        </TableHead>
                    ))}
                    {actions && (
                        <TableHead className="w-14 pr-6">
                            <span className="sr-only">Actions</span>
                        </TableHead>
                    )}
                </TableRow>
            </TableHeader>
            <TableBody>
                {rows.map((row) => (
                    <TableRow
                        key={rowKey(row)}
                        className={cn('group/row', onRowClick && 'cursor-pointer')}
                        onClick={(event) => {
                            const target = event.target as HTMLElement;

                            if (onRowClick && !target.closest(INTERACTIVE)) {
                                onRowClick(row);
                            }
                        }}
                    >
                        {columns.map((column, index) => (
                            <TableCell
                                key={column.id}
                                className={cn(
                                    'h-14',
                                    column.align === 'right' && 'text-right tabular-nums',
                                    edge(index),
                                    column.className,
                                )}
                            >
                                {column.cell(row)}
                            </TableCell>
                        ))}
                        {actions && (
                            <TableCell className="h-14 pr-6 text-right">
                                <RowActions row={row} actions={actions(row)} />
                            </TableCell>
                        )}
                    </TableRow>
                ))}
            </TableBody>
        </Table>
    );
}

function SortButton({ label, direction, alignRight, onClick }: SortButtonProps) {
    const Icon = direction === 'asc' ? ArrowUp : direction === 'desc' ? ArrowDown : ChevronsUpDown;

    return (
        <Button
            type="button"
            variant="ghost"
            size="sm"
            onClick={onClick}
            className={cn(
                'group/sort h-8 gap-1.5 px-2 text-xs font-medium',
                alignRight ? '-mr-2' : '-ml-2',
                direction ? 'text-foreground' : 'text-muted-foreground',
            )}
            aria-sort={direction === 'asc' ? 'ascending' : direction === 'desc' ? 'descending' : 'none'}
        >
            {label}
            <Icon
                className={cn(
                    'size-3.5 transition-opacity',
                    direction ? 'text-primary' : 'opacity-40 group-hover/sort:opacity-100',
                )}
            />
        </Button>
    );
}

function RowActions<T>({ row, actions }: RowActionsProps<T>) {
    if (actions.length === 0) {
        return null;
    }

    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                render={
                    <Button
                        variant="ghost"
                        size="icon"
                        aria-label="Row actions"
                        className="size-8 text-muted-foreground opacity-0 transition group-hover/row:opacity-100 focus-visible:opacity-100 data-[popup-open]:opacity-100"
                    />
                }
            >
                <MoreHorizontal />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="min-w-48">
                {actions.map((action) => (
                    <Fragment key={action.label}>
                        {action.separated && <DropdownMenuSeparator />}
                        <DropdownMenuItem
                            variant={action.destructive ? 'destructive' : 'default'}
                            onClick={() => action.onSelect(row)}
                        >
                            {action.icon && <action.icon />}
                            {action.label}
                        </DropdownMenuItem>
                    </Fragment>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

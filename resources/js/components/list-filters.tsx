import { Search, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { SelectField } from '@/components/select-field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import type { ListFiltersProps } from '@/lib/interfaces/components';
import { capitalize } from '@/lib/utils/format';

const SEARCH_DELAY_MS = 300;

/** A list's search and status filter. Both apply as you change them; there's no button to press. */
export function ListFilters({ filters, onChange, searchPlaceholder, statuses }: ListFiltersProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const applied = useRef(filters.search ?? '');
    const active = Boolean(filters.search || filters.status);

    useEffect(() => {
        if (search === applied.current) {
            return;
        }

        const timer = setTimeout(() => {
            applied.current = search;
            onChange({ search: search.trim() || null });
        }, SEARCH_DELAY_MS);

        return () => clearTimeout(timer);
    }, [search, onChange]);

    const clear = () => {
        setSearch('');
        applied.current = '';
        onChange({ search: null, status: null });
    };

    return (
        <div className="flex flex-wrap items-center gap-2">
            {searchPlaceholder && (
                <div className="relative w-full max-w-xs">
                    <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
                    <Input
                        type="search"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        placeholder={searchPlaceholder}
                        aria-label={searchPlaceholder}
                        className="pl-8"
                    />
                </div>
            )}
            {statuses && (
                <SelectField
                    name="status"
                    value={filters.status ?? 'all'}
                    onValueChange={(status) => onChange({ status: status === 'all' ? null : status })}
                    options={[
                        { value: 'all', label: 'All statuses' },
                        ...statuses.map((status) => ({ value: status, label: capitalize(status) })),
                    ]}
                    className="w-40"
                />
            )}
            {active && (
                <Button variant="ghost" size="sm" onClick={clear} className="text-muted-foreground">
                    <X /> Clear
                </Button>
            )}
        </div>
    );
}

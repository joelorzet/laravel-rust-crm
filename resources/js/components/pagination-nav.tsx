import { Link } from '@inertiajs/react';
import { ChevronLeft, ChevronRight } from 'lucide-react';

import { buttonVariants } from '@/components/ui/button';
import { cn } from '@/lib/utils';

import type { PaginationNavProps } from '@/lib/interfaces/components';

/** Previous / next links that keep the page's current filters. */
export function PaginationNav({ pagination, path, filters = {} }: PaginationNavProps) {
    const { page, lastPage, total } = pagination;

    if (lastPage <= 1) {
        return null;
    }

    const href = (target: number) => {
        const query = new URLSearchParams();
        Object.entries(filters).forEach(([key, value]) => value && query.set(key, value));
        query.set('page', String(target));

        return `${path}?${query.toString()}`;
    };
    const link = (enabled: boolean) =>
        cn(buttonVariants({ variant: 'outline', size: 'sm' }), !enabled && 'pointer-events-none opacity-50');

    return (
        <nav className="flex items-center justify-between text-sm" aria-label="Pagination">
            <span className="text-muted-foreground">
                Page {page} of {lastPage} · {total} total
            </span>
            <div className="flex gap-2">
                <Link href={href(page - 1)} className={link(page > 1)} aria-disabled={page <= 1}>
                    <ChevronLeft /> Previous
                </Link>
                <Link href={href(page + 1)} className={link(page < lastPage)} aria-disabled={page >= lastPage}>
                    Next <ChevronRight />
                </Link>
            </div>
        </nav>
    );
}

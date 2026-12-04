import { useServices } from '@/hooks/use-services';
import type { ListQuery } from '@/lib/interfaces/hooks';
import type { ListFilters, SortDirection } from '@/lib/interfaces/list';

/** Re-runs a list page's query with one thing changed, keeping the rest and going back to page 1. */
export function useListQuery(path: string, filters: ListFilters): ListQuery {
    const { navigation } = useServices();

    return {
        sort: { field: filters.sort, direction: filters.direction },
        sortBy: (field: string, direction: SortDirection) =>
            navigation.query(path, { ...filters, sort: field, direction, page: undefined }),
        filterBy: (changes: Record<string, string | null>) =>
            navigation.query(path, { ...filters, ...changes, page: undefined }),
    };
}

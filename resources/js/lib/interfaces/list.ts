export type SortDirection = 'asc' | 'desc';

export interface Sort {
    field: string | null;
    direction: SortDirection;
}

export interface Pagination {
    page: number;
    perPage: number;
    total: number;
    lastPage: number;
}

/** A list page's query string, as the server read it back. */
export interface ListFilters {
    sort: string;
    direction: SortDirection;
    search?: string | null;
    status?: string | null;
    [key: string]: string | null | undefined;
}

export interface ListPage {
    pagination: Pagination;
    filters: ListFilters;
}

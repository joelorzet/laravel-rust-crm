import type { Membership, Permission } from '@/lib/domain/organization';
import type { Sort, SortDirection } from '@/lib/interfaces/list';
import type { Routes } from '@/lib/services/routes';

/** The organization named in the URL, what the signed-in user may do there, and its URLs. */
export interface CurrentOrganization {
    organization: Membership | undefined;
    can: (permission: Permission) => boolean;
    routes: Routes;
}

export interface ListQuery {
    sort: Sort;
    sortBy: (field: string, direction: SortDirection) => void;
    /** Changes filters in one request (`null` removes one) and goes back to page 1. */
    filterBy: (changes: Record<string, string | null>) => void;
}

/** What a form inside a `FormDialog` can reach: closing the dialog it sits in. */
export interface DialogForm {
    close: () => void;
}

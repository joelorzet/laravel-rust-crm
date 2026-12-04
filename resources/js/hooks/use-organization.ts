import { usePage } from '@inertiajs/react';

import type { CurrentOrganization } from '@/lib/interfaces/hooks';
import { routes } from '@/lib/services/routes';

export function useOrganization(): CurrentOrganization {
    const { url, props } = usePage();
    const slug = url.match(/^\/orgs\/([^/?#]+)/)?.[1] ?? '';
    const organization = props.memberships.find((membership) => membership.slug === slug);

    return {
        organization,
        can: (permission) => organization?.permissions.includes(permission) ?? false,
        routes: routes(organization?.slug ?? slug),
    };
}

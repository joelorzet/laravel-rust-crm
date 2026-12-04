import { useMemo } from 'react';

import { useOrganization } from '@/hooks/use-organization';
import type { Services } from '@/lib/interfaces/services';
import { createServices } from '@/lib/services/services';

/** The services for the organization in the URL, built once per organization. */
export function useServices(): Services {
    const { routes } = useOrganization();

    // Routes are rebuilt on every render; the organization's dashboard URL is a stable key for them...
    return useMemo(() => createServices(routes), [routes.dashboard]);
}

import '@inertiajs/core';

import type { Membership } from '@/lib/domain/organization';
import type { User } from '@/lib/domain/user';

/** What every page receives from `HandleInertiaRequests::share`, and what controllers flash. */
declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: {
            toast?: string;
        };
        sharedPageProps: {
            name: string;
            auth: { user: User | null };
            memberships: Membership[];
            status: string | null;
        };
    }
}

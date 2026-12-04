import { Head, Link } from '@inertiajs/react';

import { buttonVariants } from '@/components/ui/button';
import type { ErrorProps } from '@/lib/interfaces/pages';
import { accountRoutes } from '@/lib/services/routes';

const titles: Record<number, string> = {
    403: 'You can’t do that here',
    404: 'Nothing here',
    419: 'This page expired',
    500: 'Something went wrong',
};

export default function Error({ error }: ErrorProps) {
    return (
        <div className="flex min-h-svh flex-col items-center justify-center gap-4 bg-muted p-6 text-center">
            <Head title={titles[error.status] ?? 'Error'} />
            <span className="text-sm font-medium text-muted-foreground">{error.status}</span>
            <h1 className="text-2xl font-semibold tracking-tight">{titles[error.status] ?? 'Error'}</h1>
            <p className="max-w-md text-sm text-muted-foreground">{error.message}</p>
            <Link href={accountRoutes.organizations} className={buttonVariants({ variant: 'outline' })}>
                Back to your organizations
            </Link>
        </div>
    );
}

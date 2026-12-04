import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { ConfirmProvider } from '@/components/confirm-dialog';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: 'oklch(0.51 0.23 277)',
    },
    withApp: (app) => <ConfirmProvider>{app}</ConfirmProvider>,
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}

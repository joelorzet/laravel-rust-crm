import type { ConfirmOptions } from '@/lib/interfaces/confirm';

export interface StatusTransition {
    label: string;
    /** Ends, retires or takes something away, so it's drawn in red and asks first. */
    destructive: boolean;
    confirm?: ConfirmOptions;
}

/** How moving to `status` reads, and whether it needs confirming. Moves forward don't ask; moves that end something do. */
export function transitionTo(status: string, subject: string): StatusTransition {
    switch (status) {
        case 'active':
            return { label: 'Activate', destructive: false };
        case 'archived':
            return {
                label: 'Archive',
                destructive: true,
                confirm: {
                    title: `Archive ${subject}?`,
                    description: 'It leaves day-to-day lists. You can activate it again later.',
                    confirmLabel: 'Archive',
                    destructive: true,
                },
            };
        case 'placed':
            return { label: 'Place order', destructive: false };
        case 'paid':
            return { label: 'Mark as paid', destructive: false };
        case 'fulfilled':
            return {
                label: 'Mark as fulfilled',
                destructive: false,
                confirm: {
                    title: `Fulfil ${subject}?`,
                    description: 'A fulfilled order is final and can no longer change.',
                    confirmLabel: 'Mark as fulfilled',
                },
            };
        case 'cancelled':
            return {
                label: 'Cancel order',
                destructive: true,
                confirm: {
                    title: `Cancel ${subject}?`,
                    description: 'A cancelled order is final and can’t be reopened.',
                    confirmLabel: 'Cancel order',
                    destructive: true,
                },
            };
        default:
            return { label: status, destructive: false };
    }
}

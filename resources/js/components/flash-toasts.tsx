import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { toast } from 'sonner';

import { Toaster } from '@/components/ui/sonner';

/** Shows each message a controller flashes with `inertia::flash("toast", ..)`. */
export function FlashToasts() {
    const { flash } = usePage();
    const message = flash.toast;

    useEffect(() => {
        if (typeof message === 'string') {
            toast.success(message);
        }
    }, [message]);

    return <Toaster position="bottom-right" />;
}

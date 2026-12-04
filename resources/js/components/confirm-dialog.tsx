import { createContext, useCallback, useContext, useRef, useState } from 'react';

import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import type { Confirm, ConfirmOptions } from '@/lib/interfaces/confirm';
import type { ConfirmProviderProps } from '@/lib/interfaces/components';

const ConfirmContext = createContext<Confirm | null>(null);

/** Renders the one confirmation modal the app needs, for any component below it to ask through `useConfirm`. */
export function ConfirmProvider({ children }: ConfirmProviderProps) {
    const [options, setOptions] = useState<ConfirmOptions | null>(null);
    const resolve = useRef<(confirmed: boolean) => void>(() => {});

    const confirm = useCallback<Confirm>(
        (next) =>
            new Promise((done) => {
                resolve.current = done;
                setOptions(next);
            }),
        [],
    );

    const settle = (confirmed: boolean) => {
        resolve.current(confirmed);
        resolve.current = () => {};
        setOptions(null);
    };

    return (
        <ConfirmContext.Provider value={confirm}>
            {children}
            <AlertDialog open={options !== null} onOpenChange={(open) => !open && settle(false)}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>{options?.title}</AlertDialogTitle>
                        {options?.description && <AlertDialogDescription>{options.description}</AlertDialogDescription>}
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel onClick={() => settle(false)}>
                            {options?.cancelLabel ?? 'Cancel'}
                        </AlertDialogCancel>
                        <AlertDialogAction
                            variant={options?.destructive ? 'destructive' : 'default'}
                            onClick={() => settle(true)}
                        >
                            {options?.confirmLabel ?? 'Confirm'}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </ConfirmContext.Provider>
    );
}

/** Asks the user to confirm, resolving to `true` only when they do. */
export function useConfirm(): Confirm {
    const confirm = useContext(ConfirmContext);

    if (!confirm) {
        throw new Error('useConfirm needs a <ConfirmProvider> above it');
    }

    return confirm;
}

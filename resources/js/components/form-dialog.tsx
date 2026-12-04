import { createContext, useContext, useState } from 'react';

import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import type { FormDialogProps } from '@/lib/interfaces/components';
import type { DialogForm } from '@/lib/interfaces/hooks';

const DialogFormContext = createContext<DialogForm | null>(null);

/** The dialog a form sits in, or `null` when it's on a page of its own. */
export function useDialogForm(): DialogForm | null {
    return useContext(DialogFormContext);
}

/**
 * A form in a modal. `children` receives `close`, which the form calls once the server accepts it;
 * until then the dialog stays open and shows the validation errors.
 */
export function FormDialog({
    trigger,
    title,
    description,
    children,
    className,
    open: controlledOpen,
    onOpenChange,
}: FormDialogProps) {
    const [uncontrolledOpen, setUncontrolledOpen] = useState(false);
    const open = controlledOpen ?? uncontrolledOpen;
    const setOpen = onOpenChange ?? setUncontrolledOpen;
    const close = () => setOpen(false);

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            {trigger && <DialogTrigger render={trigger} />}
            <DialogContent className={className ?? 'sm:max-w-lg'}>
                <DialogHeader>
                    <DialogTitle className="text-lg">{title}</DialogTitle>
                    {description && <DialogDescription>{description}</DialogDescription>}
                </DialogHeader>
                <DialogFormContext.Provider value={{ close }}>{children(close)}</DialogFormContext.Provider>
            </DialogContent>
        </Dialog>
    );
}

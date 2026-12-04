import { useDialogForm } from '@/components/form-dialog';
import { Button } from '@/components/ui/button';
import { DialogClose, DialogFooter } from '@/components/ui/dialog';
import type { FormActionsProps } from '@/lib/interfaces/components';

/**
 * A form's buttons. Inside a dialog they become its footer, with Cancel beside the submit; on a page
 * they sit at the bottom right of the form.
 */
export function FormActions({ submit, processing, destructive = false }: FormActionsProps) {
    const dialog = useDialogForm();
    const button = (
        <Button type="submit" disabled={processing} variant={destructive ? 'destructive' : 'default'}>
            {processing ? 'Saving…' : submit}
        </Button>
    );

    if (dialog) {
        return (
            <DialogFooter className="mt-2">
                <DialogClose render={<Button type="button" variant="outline" />}>Cancel</DialogClose>
                {button}
            </DialogFooter>
        );
    }

    return <div className="flex justify-end gap-2 border-t pt-4">{button}</div>;
}

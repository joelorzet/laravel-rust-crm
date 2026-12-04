import type { ComponentProps } from 'react';

import { useConfirm } from '@/components/confirm-dialog';
import { Button } from '@/components/ui/button';
import type { ConfirmOptions } from '@/lib/interfaces/confirm';

/** A button that only acts once the user confirms. */
export function ConfirmButton({
    confirm: options,
    onConfirm,
    variant = 'outline',
    ...button
}: Omit<ComponentProps<typeof Button>, 'onClick'> & { confirm: ConfirmOptions; onConfirm: () => void }) {
    const confirm = useConfirm();

    return (
        <Button
            variant={variant}
            onClick={async () => {
                if (await confirm(options)) {
                    onConfirm();
                }
            }}
            {...button}
        />
    );
}

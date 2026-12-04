import type { ReactNode } from 'react';

export interface ConfirmOptions {
    title: string;
    description?: ReactNode;
    confirmLabel?: string;
    cancelLabel?: string;
    /** Paints the confirm button red, for actions that delete or take something away. */
    destructive?: boolean;
}

export type Confirm = (options: ConfirmOptions) => Promise<boolean>;

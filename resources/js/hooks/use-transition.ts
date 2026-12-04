import { useConfirm } from '@/components/confirm-dialog';
import { transitionTo } from '@/lib/domain/status-transitions';

/** Runs a status change, asking first when the move ends or retires something. */
export function useTransition() {
    const confirm = useConfirm();

    return async (status: string, subject: string, apply: () => void) => {
        const transition = transitionTo(status, subject);

        if (transition.confirm && !(await confirm(transition.confirm))) {
            return;
        }

        apply();
    };
}

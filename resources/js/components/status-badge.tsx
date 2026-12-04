import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/utils';
import { capitalize } from '@/lib/utils/format';
import type { StatusBadgeProps } from '@/lib/interfaces/components';

const tones: Record<string, string> = {
    lead: 'bg-sky-500/10 text-sky-700 dark:text-sky-300',
    active: 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-300',
    churned: 'bg-zinc-500/10 text-zinc-600 dark:text-zinc-300',
    draft: 'bg-zinc-500/10 text-zinc-600 dark:text-zinc-300',
    placed: 'bg-sky-500/10 text-sky-700 dark:text-sky-300',
    paid: 'bg-violet-500/10 text-violet-700 dark:text-violet-300',
    fulfilled: 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-300',
    cancelled: 'bg-red-500/10 text-red-700 dark:text-red-300',
    archived: 'bg-amber-500/10 text-amber-700 dark:text-amber-300',
    owner: 'bg-primary/10 text-primary',
    admin: 'bg-violet-500/10 text-violet-700 dark:text-violet-300',
    member: 'bg-sky-500/10 text-sky-700 dark:text-sky-300',
    viewer: 'bg-zinc-500/10 text-zinc-600 dark:text-zinc-300',
};

export function StatusBadge({ status }: StatusBadgeProps) {
    return (
        <Badge variant="secondary" className={cn('border-transparent', tones[status])}>
            {capitalize(status)}
        </Badge>
    );
}

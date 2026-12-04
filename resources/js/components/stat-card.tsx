import { Card, CardContent, CardDescription, CardHeader } from '@/components/ui/card';
import type { StatCardProps } from '@/lib/interfaces/components';
import { cn } from '@/lib/utils';

export function StatCard({ title, value, hint, icon: Icon, tone }: StatCardProps) {
    return (
        <Card>
            <CardHeader className="flex flex-row items-center justify-between">
                <CardDescription>{title}</CardDescription>
                <span className={cn('flex size-8 items-center justify-center rounded-lg', tone)}>
                    <Icon className="size-4" />
                </span>
            </CardHeader>
            <CardContent className="flex flex-col gap-1">
                <span className="text-2xl font-semibold tabular-nums">{value}</span>
                <span className="text-xs text-muted-foreground">{hint}</span>
            </CardContent>
        </Card>
    );
}

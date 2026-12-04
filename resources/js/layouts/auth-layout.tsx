import { Head, usePage } from '@inertiajs/react';
import { Building2 } from 'lucide-react';

import { FlashToasts } from '@/components/flash-toasts';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import type { AuthLayoutProps } from '@/lib/interfaces/layout';

export default function AuthLayout({ title, description, children, footer }: AuthLayoutProps) {
    const { name } = usePage().props;

    return (
        <div className="flex min-h-svh flex-col items-center justify-center gap-6 bg-muted p-6 md:p-10">
            <Head title={title} />
            <div className="flex w-full max-w-sm flex-col gap-6">
                <div className="flex items-center gap-2 self-center font-medium">
                    <div className="flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground">
                        <Building2 className="size-4" />
                    </div>
                    {name}
                </div>
                <Card>
                    <CardHeader className="text-center">
                        <CardTitle className="text-xl">{title}</CardTitle>
                        <CardDescription>{description}</CardDescription>
                    </CardHeader>
                    <CardContent>{children}</CardContent>
                </Card>
                <p className="text-center text-sm text-muted-foreground">{footer}</p>
            </div>
            <FlashToasts />
        </div>
    );
}

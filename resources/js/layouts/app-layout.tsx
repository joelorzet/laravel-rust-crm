import { Head, Link } from '@inertiajs/react';
import { Fragment } from 'react';

import { AppSidebar } from '@/components/app-sidebar';
import { FlashToasts } from '@/components/flash-toasts';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Separator } from '@/components/ui/separator';
import { SidebarInset, SidebarProvider, SidebarTrigger } from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import type { AppLayoutProps } from '@/lib/interfaces/layout';

export default function AppLayout({ title, breadcrumbs = [], children }: AppLayoutProps) {
    return (
        <TooltipProvider>
            <Head title={title} />
            <SidebarProvider>
                <AppSidebar />
                <SidebarInset>
                    <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
                        <SidebarTrigger className="-ml-1" />
                        <Separator orientation="vertical" className="mr-2 data-[orientation=vertical]:h-4" />
                        <Breadcrumb>
                            <BreadcrumbList>
                                {breadcrumbs.map((crumb, index) => (
                                    <Fragment key={crumb.title}>
                                        {index > 0 && <BreadcrumbSeparator />}
                                        <BreadcrumbItem>
                                            {crumb.href ? (
                                                <BreadcrumbLink render={<Link href={crumb.href} />}>
                                                    {crumb.title}
                                                </BreadcrumbLink>
                                            ) : (
                                                <BreadcrumbPage>{crumb.title}</BreadcrumbPage>
                                            )}
                                        </BreadcrumbItem>
                                    </Fragment>
                                ))}
                            </BreadcrumbList>
                        </Breadcrumb>
                    </header>
                    <main className="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-6 p-4 md:p-8">{children}</main>
                </SidebarInset>
            </SidebarProvider>
            <FlashToasts />
        </TooltipProvider>
    );
}

import type { ReactNode } from 'react';

export interface Crumb {
    title: string;
    href?: string;
}

export interface AppLayoutProps {
    title: string;
    breadcrumbs?: Crumb[];
    children: ReactNode;
}

export interface AuthLayoutProps {
    title: string;
    description: string;
    children: ReactNode;
    footer: ReactNode;
}

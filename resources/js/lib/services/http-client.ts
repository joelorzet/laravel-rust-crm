import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/react';

/** Sends requests as Inertia visits, so the server's redirect, errors and flash land on the page. */
export class HttpClient {
    private readonly defaults: VisitOptions = { preserveScroll: true };

    get(url: string, query: Record<string, string>, options?: VisitOptions): void {
        router.get(url, query, { preserveState: true, replace: true, ...this.defaults, ...options });
    }

    put(url: string, data: Record<string, string | number>, options?: VisitOptions): void {
        router.put(url, data, { ...this.defaults, ...options });
    }

    delete(url: string, options?: VisitOptions): void {
        router.delete(url, { ...this.defaults, ...options });
    }

    visit(url: string): void {
        router.visit(url);
    }
}

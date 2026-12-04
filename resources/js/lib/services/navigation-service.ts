import type { HttpClient } from '@/lib/services/http-client';

export class NavigationService {
    constructor(private readonly http: HttpClient) {}

    open(url: string): void {
        this.http.visit(url);
    }

    /** Re-runs a list page's query, dropping empty values. */
    query(path: string, params: Record<string, string | null | undefined>): void {
        const query = Object.fromEntries(
            Object.entries(params).filter(
                (entry): entry is [string, string] => typeof entry[1] === 'string' && entry[1] !== '',
            ),
        );

        this.http.get(path, query);
    }
}

import type { HttpClient } from '@/lib/services/http-client';
import type { Routes } from '@/lib/services/routes';

export class CustomersService {
    constructor(
        private readonly http: HttpClient,
        private readonly routes: Routes,
    ) {}

    remove(id: string): void {
        this.http.delete(this.routes.customers.show(id));
    }
}

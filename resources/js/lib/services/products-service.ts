import type { ProductStatus } from '@/lib/domain/product';
import type { HttpClient } from '@/lib/services/http-client';
import type { Routes } from '@/lib/services/routes';

export class ProductsService {
    constructor(
        private readonly http: HttpClient,
        private readonly routes: Routes,
    ) {}

    changeStatus(id: string, status: ProductStatus): void {
        this.http.put(this.routes.products.status(id), { status });
    }
}

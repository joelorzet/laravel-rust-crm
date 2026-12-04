import type { OrderStatus } from '@/lib/domain/order';
import type { HttpClient } from '@/lib/services/http-client';
import type { Routes } from '@/lib/services/routes';

export class OrdersService {
    constructor(
        private readonly http: HttpClient,
        private readonly routes: Routes,
    ) {}

    changeStatus(id: string, status: OrderStatus): void {
        this.http.put(this.routes.orders.status(id), { status });
    }
}

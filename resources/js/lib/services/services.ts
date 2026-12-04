import type { Services } from '@/lib/interfaces/services';
import { CustomersService } from '@/lib/services/customers-service';
import { HttpClient } from '@/lib/services/http-client';
import { MembersService } from '@/lib/services/members-service';
import { NavigationService } from '@/lib/services/navigation-service';
import { OrdersService } from '@/lib/services/orders-service';
import { ProductsService } from '@/lib/services/products-service';
import { ProjectsService } from '@/lib/services/projects-service';
import type { Routes } from '@/lib/services/routes';

/**
 * The one place that decides what each service gets. A service that needs another takes it in its
 * constructor, and is built here after it.
 */
export function createServices(routes: Routes, http: HttpClient = new HttpClient()): Services {
    return {
        navigation: new NavigationService(http),
        customers: new CustomersService(http, routes),
        products: new ProductsService(http, routes),
        orders: new OrdersService(http, routes),
        projects: new ProjectsService(http, routes),
        members: new MembersService(http, routes),
    };
}

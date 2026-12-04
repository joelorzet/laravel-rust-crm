import type { CustomersService } from '@/lib/services/customers-service';
import type { MembersService } from '@/lib/services/members-service';
import type { NavigationService } from '@/lib/services/navigation-service';
import type { OrdersService } from '@/lib/services/orders-service';
import type { ProductsService } from '@/lib/services/products-service';
import type { ProjectsService } from '@/lib/services/projects-service';

/** Every UI service, built for one organization by `createServices`. */
export interface Services {
    navigation: NavigationService;
    customers: CustomersService;
    products: ProductsService;
    orders: OrdersService;
    projects: ProjectsService;
    members: MembersService;
}

import type { Customer, CustomerStatus } from '@/lib/domain/customer';
import type { DashboardStats } from '@/lib/domain/dashboard';
import type { Member } from '@/lib/domain/member';
import type { Order, OrderStatus } from '@/lib/domain/order';
import type { Membership, Role } from '@/lib/domain/organization';
import type { Product, ProductChoice, ProductStatus } from '@/lib/domain/product';
import type { Project, ProjectStatus } from '@/lib/domain/project';
import type { ListPage } from '@/lib/interfaces/list';

/** What each Inertia page receives from its controller. Keep in step with the `props!` it renders. */
export interface OrganizationsIndexProps {
    memberships: Membership[];
}

export interface DashboardProps {
    stats: DashboardStats;
    recentOrders: Order[];
}

export interface CustomersIndexProps extends ListPage {
    customers: Customer[];
    statuses: CustomerStatus[];
}

export interface CustomersShowProps {
    customer: Customer;
    statuses: CustomerStatus[];
}

export interface ProductsIndexProps extends ListPage {
    products: Product[];
    statuses: ProductStatus[];
}

export interface OrdersIndexProps extends ListPage {
    orders: Order[];
    statuses: OrderStatus[];
}

export interface OrdersCreateProps {
    customers: { id: string; name: string }[];
    products: ProductChoice[];
}

export interface OrdersShowProps {
    order: Order;
}

export interface ProjectsIndexProps extends ListPage {
    projects: Project[];
    statuses: ProjectStatus[];
}

export interface ProjectsShowProps {
    project: Project;
}

export interface MembersIndexProps {
    members: Member[];
    roles: Role[];
}

export interface ErrorProps {
    error: { status: number; message: string };
}

/** Every URL the app links or submits to, in one place. Mirrors the module route files on the server. */
export function routes(organization: string) {
    const base = `/orgs/${organization}`;

    return {
        dashboard: base,
        customers: {
            index: `${base}/customers`,
            show: (id: string) => `${base}/customers/${id}`,
        },
        products: {
            index: `${base}/products`,
            show: (id: string) => `${base}/products/${id}`,
            status: (id: string) => `${base}/products/${id}/status`,
        },
        orders: {
            index: `${base}/orders`,
            create: `${base}/orders/create`,
            show: (id: string) => `${base}/orders/${id}`,
            status: (id: string) => `${base}/orders/${id}/status`,
        },
        projects: {
            index: `${base}/projects`,
            show: (id: string) => `${base}/projects/${id}`,
            status: (id: string) => `${base}/projects/${id}/status`,
        },
        members: {
            index: `${base}/members`,
            show: (userId: number) => `${base}/members/${userId}`,
        },
    };
}

export type Routes = ReturnType<typeof routes>;

export const accountRoutes = {
    organizations: '/orgs',
    login: '/login',
    register: '/register',
    logout: '/logout',
};

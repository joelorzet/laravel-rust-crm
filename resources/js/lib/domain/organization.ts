export type Role = 'owner' | 'admin' | 'member' | 'viewer';

export type Permission =
    | 'view_workspace'
    | 'manage_customers'
    | 'manage_projects'
    | 'manage_orders'
    | 'manage_products'
    | 'manage_members';

/** An organization as the signed-in user sees it, with what their role allows there. */
export interface Membership {
    id: string;
    name: string;
    slug: string;
    role: Role;
    permissions: Permission[];
}

export const ROLE_DESCRIPTIONS: Record<Role, string> = {
    owner: 'Everything, including managing admins and owners',
    admin: 'Everything, including the catalog and members',
    member: 'Customers, orders and projects',
    viewer: 'Read only',
};

/** The roles `role` may hand out: only an owner grants admin or owner. Mirrors the server's rule. */
export function grantableRoles(role: Role | undefined, roles: Role[]): Role[] {
    return roles.filter((candidate) => role === 'owner' || candidate === 'member' || candidate === 'viewer');
}

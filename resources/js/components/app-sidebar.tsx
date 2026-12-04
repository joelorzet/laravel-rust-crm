import { Link, usePage } from '@inertiajs/react';
import {
    Building2,
    ChevronsUpDown,
    FolderKanban,
    LayoutDashboard,
    LogOut,
    Package,
    Plus,
    ShoppingCart,
    UserCog,
    Users,
} from 'lucide-react';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarRail,
} from '@/components/ui/sidebar';
import { useOrganization } from '@/hooks/use-organization';
import { accountRoutes, routes as routesOf } from '@/lib/services/routes';
import { capitalize, initials } from '@/lib/utils/format';

export function AppSidebar() {
    const { url, props } = usePage();
    const { organization, routes } = useOrganization();
    const user = props.auth.user;

    const workspace = [
        { title: 'Dashboard', href: routes.dashboard, icon: LayoutDashboard, exact: true },
        { title: 'Customers', href: routes.customers.index, icon: Users },
        { title: 'Orders', href: routes.orders.index, icon: ShoppingCart },
        { title: 'Products', href: routes.products.index, icon: Package },
        { title: 'Projects', href: routes.projects.index, icon: FolderKanban },
    ];
    const isActive = (href: string, exact = false) =>
        exact ? url.split('?')[0] === href : url === href || url.startsWith(`${href}/`) || url.startsWith(`${href}?`);

    return (
        <Sidebar collapsible="icon" variant="inset">
            <SidebarHeader>
                <OrganizationSwitcher />
            </SidebarHeader>

            {organization && (
                <SidebarContent>
                    <SidebarGroup>
                        <SidebarGroupLabel>Workspace</SidebarGroupLabel>
                        <SidebarMenu>
                            {workspace.map((item) => (
                                <SidebarMenuItem key={item.title}>
                                    <SidebarMenuButton
                                        tooltip={item.title}
                                        isActive={isActive(item.href, item.exact)}
                                        render={<Link href={item.href} />}
                                    >
                                        <item.icon />
                                        <span>{item.title}</span>
                                    </SidebarMenuButton>
                                </SidebarMenuItem>
                            ))}
                        </SidebarMenu>
                    </SidebarGroup>
                    <SidebarGroup>
                        <SidebarGroupLabel>Organization</SidebarGroupLabel>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton
                                    tooltip="Members"
                                    isActive={isActive(routes.members.index)}
                                    render={<Link href={routes.members.index} />}
                                >
                                    <UserCog />
                                    <span>Members</span>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarGroup>
                </SidebarContent>
            )}

            <SidebarFooter>
                {user && (
                    <SidebarMenu>
                        <SidebarMenuItem>
                            <DropdownMenu>
                                <DropdownMenuTrigger render={<SidebarMenuButton size="lg" />}>
                                    <Avatar className="size-8 rounded-lg">
                                        <AvatarFallback className="rounded-lg">{initials(user.name)}</AvatarFallback>
                                    </Avatar>
                                    <div className="grid flex-1 text-left text-sm leading-tight">
                                        <span className="truncate font-medium">{user.name}</span>
                                        <span className="truncate text-xs text-muted-foreground">{user.email}</span>
                                    </div>
                                    <ChevronsUpDown className="ml-auto size-4" />
                                </DropdownMenuTrigger>
                                <DropdownMenuContent side="top" align="start" className="min-w-56">
                                    <DropdownMenuItem
                                        render={<Link href={accountRoutes.logout} method="post" as="button" />}
                                    >
                                        <LogOut />
                                        Log out
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </SidebarMenuItem>
                    </SidebarMenu>
                )}
            </SidebarFooter>
            <SidebarRail />
        </Sidebar>
    );
}

function OrganizationSwitcher() {
    const { props } = usePage();
    const { organization } = useOrganization();

    return (
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu>
                    <DropdownMenuTrigger render={<SidebarMenuButton size="lg" />}>
                        <div className="flex aspect-square size-8 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                            <Building2 className="size-4" />
                        </div>
                        <div className="grid flex-1 text-left text-sm leading-tight">
                            <span className="truncate font-medium">{organization?.name ?? props.name}</span>
                            <span className="truncate text-xs text-muted-foreground">
                                {organization ? capitalize(organization.role) : 'Choose an organization'}
                            </span>
                        </div>
                        <ChevronsUpDown className="ml-auto size-4" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="start" className="min-w-64">
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>Organizations</DropdownMenuLabel>
                            {props.memberships.map((membership) => (
                                <DropdownMenuItem
                                    key={membership.id}
                                    render={<Link href={routesOf(membership.slug).dashboard} />}
                                >
                                    <Building2 />
                                    <span className="flex-1 truncate">{membership.name}</span>
                                    <span className="text-xs text-muted-foreground">{capitalize(membership.role)}</span>
                                </DropdownMenuItem>
                            ))}
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem render={<Link href={accountRoutes.organizations} />}>
                            <Plus />
                            New organization
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    );
}

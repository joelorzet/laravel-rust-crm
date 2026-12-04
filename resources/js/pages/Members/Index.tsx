import { Form } from '@inertiajs/react';
import { UserMinus, UserPlus } from 'lucide-react';

import { useConfirm } from '@/components/confirm-dialog';
import { DataTable } from '@/components/data-table';
import { FormActions } from '@/components/form-actions';
import { FormDialog } from '@/components/form-dialog';
import { FormField } from '@/components/form-field';
import { PageHeader } from '@/components/page-header';
import { SelectField } from '@/components/select-field';
import { StatusBadge } from '@/components/status-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { FieldGroup } from '@/components/ui/field';
import { useOrganization } from '@/hooks/use-organization';
import { useServices } from '@/hooks/use-services';
import AppLayout from '@/layouts/app-layout';
import type { Member } from '@/lib/domain/member';
import { grantableRoles, ROLE_DESCRIPTIONS, type Role } from '@/lib/domain/organization';
import type { MembersIndexProps } from '@/lib/interfaces/pages';
import type { Column, RowAction } from '@/lib/interfaces/table';
import { capitalize, formatDate, initials } from '@/lib/utils/format';

export default function Index({ members, roles }: MembersIndexProps) {
    const { organization, can, routes } = useOrganization();
    const services = useServices();
    const confirm = useConfirm();
    const manager = can('manage_members');
    const grantable = grantableRoles(organization?.role, roles);
    const roleOptions = grantable.map((role) => ({ value: role, label: capitalize(role) }));
    const manageable = (member: Member) => manager && !member.isYou && grantable.includes(member.role);

    const changeRole = async (member: Member, role: Role) => {
        const confirmed = await confirm({
            title: `Make ${member.name} ${role === 'admin' || role === 'owner' ? 'an' : 'a'} ${role}?`,
            description: (
                <>
                    {capitalize(member.role)} → {capitalize(role)}. As {role}, they can do:{' '}
                    {ROLE_DESCRIPTIONS[role].toLowerCase()}.
                </>
            ),
            confirmLabel: 'Change role',
        });

        if (confirmed) {
            services.members.changeRole(member.userId, role);
        }
    };

    const remove = async (member: Member) => {
        const confirmed = await confirm({
            title: `Remove ${member.name}?`,
            description: 'They lose access to this organization right away.',
            confirmLabel: 'Remove',
            destructive: true,
        });

        if (confirmed) {
            services.members.remove(member.userId);
        }
    };

    const columns: Column<Member>[] = [
        {
            id: 'person',
            header: 'Person',
            cell: (member) => (
                <div className="flex items-center gap-3">
                    <Avatar className="size-8">
                        <AvatarFallback className="bg-primary/10 text-primary">{initials(member.name)}</AvatarFallback>
                    </Avatar>
                    <div className="flex flex-col">
                        <span className="font-medium">
                            {member.name} {member.isYou && <span className="text-muted-foreground">(you)</span>}
                        </span>
                        <span className="text-xs text-muted-foreground">{member.email}</span>
                    </div>
                </div>
            ),
        },
        {
            id: 'role',
            header: 'Role',
            cell: (member) =>
                manageable(member) ? (
                    <SelectField
                        name={`role-${member.userId}`}
                        value={member.role}
                        options={roleOptions}
                        onValueChange={(role) => role !== member.role && void changeRole(member, role as Role)}
                        className="w-32"
                    />
                ) : (
                    <div className="flex flex-col gap-1">
                        <StatusBadge status={member.role} />
                        <span className="text-xs text-muted-foreground">{ROLE_DESCRIPTIONS[member.role]}</span>
                    </div>
                ),
        },
        {
            id: 'joined',
            header: 'Joined',
            align: 'right',
            cell: (member) => formatDate(member.joinedAt),
            className: 'text-muted-foreground',
        },
    ];

    const actions = (member: Member): RowAction<Member>[] =>
        manageable(member)
            ? [{ label: 'Remove from organization', icon: UserMinus, destructive: true, onSelect: remove }]
            : [];

    return (
        <AppLayout
            title="Members"
            breadcrumbs={[{ title: organization?.name ?? '', href: routes.dashboard }, { title: 'Members' }]}
        >
            <PageHeader
                title="Members"
                description="Who works in this organization, and what their role lets them do."
                actions={
                    manager && (
                        <FormDialog
                            title="Add a member"
                            description="They need an account already. Admins can add members and viewers; owners can add anyone."
                            trigger={
                                <Button>
                                    <UserPlus /> Add member
                                </Button>
                            }
                        >
                            {(close) => (
                                <Form action={routes.members.index} method="post" onSuccess={close}>
                                    {({ errors, processing }) => (
                                        <FieldGroup>
                                            <FormField
                                                label="Email"
                                                name="email"
                                                type="email"
                                                placeholder="name@example.com"
                                                required
                                                error={errors.email}
                                            />
                                            <SelectField
                                                label="Role"
                                                name="role"
                                                defaultValue="member"
                                                options={roleOptions}
                                                error={errors.role}
                                            />
                                            <FormActions submit="Add member" processing={processing} />
                                        </FieldGroup>
                                    )}
                                </Form>
                            )}
                        </FormDialog>
                    )
                }
            />

            <Card className="py-0">
                <CardContent className="px-0">
                    <DataTable
                        columns={columns}
                        rows={members}
                        rowKey={(member) => member.userId}
                        actions={manager ? actions : undefined}
                    />
                </CardContent>
            </Card>
        </AppLayout>
    );
}

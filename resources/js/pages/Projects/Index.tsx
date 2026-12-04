import { Form, Link } from '@inertiajs/react';
import { Archive, CirclePlay, ExternalLink, FolderKanban, Plus, Trash2 } from 'lucide-react';

import { useConfirm } from '@/components/confirm-dialog';
import { DataTable } from '@/components/data-table';
import { EmptyState } from '@/components/empty-state';
import { ListFilters } from '@/components/list-filters';
import { FormActions } from '@/components/form-actions';
import { FormDialog } from '@/components/form-dialog';
import { FormField } from '@/components/form-field';
import { PageHeader } from '@/components/page-header';
import { PaginationNav } from '@/components/pagination-nav';

import { StatusBadge } from '@/components/status-badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { FieldGroup } from '@/components/ui/field';

import { useListQuery } from '@/hooks/use-list-query';
import { useOrganization } from '@/hooks/use-organization';
import { useServices } from '@/hooks/use-services';
import { useTransition } from '@/hooks/use-transition';
import AppLayout from '@/layouts/app-layout';
import type { Project } from '@/lib/domain/project';
import { transitionTo } from '@/lib/domain/status-transitions';
import type { ProjectsIndexProps } from '@/lib/interfaces/pages';
import type { Column, RowAction } from '@/lib/interfaces/table';
import { formatDate } from '@/lib/utils/format';

export default function Index({ projects, pagination, filters, statuses }: ProjectsIndexProps) {
    const { organization, can, routes } = useOrganization();
    const services = useServices();
    const { sort, sortBy, filterBy } = useListQuery(routes.projects.index, filters);
    const transition = useTransition();
    const confirm = useConfirm();
    const editable = can('manage_projects');

    const columns: Column<Project>[] = [
        {
            id: 'name',
            header: 'Name',
            sortable: true,
            cell: (project) => (
                <div className="flex flex-col">
                    <Link
                        href={routes.projects.show(project.id)}
                        className="font-medium hover:text-primary hover:underline"
                    >
                        {project.name}
                    </Link>
                    {project.description && (
                        <span className="line-clamp-1 text-xs text-muted-foreground">{project.description}</span>
                    )}
                </div>
            ),
        },
        { id: 'status', header: 'Status', sortable: true, cell: (project) => <StatusBadge status={project.status} /> },
        {
            id: 'created_at',
            header: 'Started',
            sortable: true,
            align: 'right',
            cell: (project) => formatDate(project.createdAt),
            className: 'text-muted-foreground',
        },
    ];

    const remove = async (project: Project) => {
        const confirmed = await confirm({
            title: `Delete ${project.name}?`,
            description: 'Its name becomes free for a new project.',
            confirmLabel: 'Delete project',
            destructive: true,
        });

        if (confirmed) {
            services.projects.remove(project.id);
        }
    };

    const actions = (project: Project): RowAction<Project>[] => [
        {
            label: 'Open',
            icon: ExternalLink,
            onSelect: () => services.navigation.open(routes.projects.show(project.id)),
        },
        ...(editable
            ? [
                  ...project.nextStatuses.map((status) => {
                      const { label, destructive } = transitionTo(status, project.name);

                      return {
                          label,
                          icon: status === 'archived' ? Archive : CirclePlay,
                          onSelect: () =>
                              transition(status, project.name, () =>
                                  services.projects.changeStatus(project.id, status),
                              ),
                          destructive,
                      };
                  }),
                  { label: 'Delete', icon: Trash2, destructive: true, separated: true, onSelect: remove },
              ]
            : []),
    ];

    return (
        <AppLayout
            title="Projects"
            breadcrumbs={[{ title: organization?.name ?? '', href: routes.dashboard }, { title: 'Projects' }]}
        >
            <PageHeader
                title="Projects"
                description="Internal work, from draft to archive."
                actions={
                    editable && (
                        <FormDialog
                            title="New project"
                            description="It starts as a draft."
                            trigger={
                                <Button>
                                    <Plus /> New project
                                </Button>
                            }
                        >
                            {(close) => (
                                <Form action={routes.projects.index} method="post" onSuccess={close}>
                                    {({ errors, processing }) => (
                                        <FieldGroup>
                                            <FormField
                                                label="Name"
                                                name="name"
                                                maxLength={255}
                                                required
                                                error={errors.name}
                                            />
                                            <FormField
                                                label="Description"
                                                name="description"
                                                multiline
                                                rows={4}
                                                error={errors.description}
                                                description="Optional, up to 2000 characters."
                                            />
                                            <FormActions submit="Create project" processing={processing} />
                                        </FieldGroup>
                                    )}
                                </Form>
                            )}
                        </FormDialog>
                    )
                }
            />

            <ListFilters filters={filters} onChange={filterBy} searchPlaceholder="Search by name" statuses={statuses} />

            {projects.length === 0 ? (
                <EmptyState
                    icon={FolderKanban}
                    title="No projects found"
                    description="Start one, or loosen the filters."
                />
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <DataTable
                            columns={columns}
                            rows={projects}
                            rowKey={(project) => project.id}
                            sort={sort}
                            onSort={sortBy}
                            actions={actions}
                            onRowClick={(project) => services.navigation.open(routes.projects.show(project.id))}
                        />
                    </CardContent>
                </Card>
            )}

            <PaginationNav pagination={pagination} path={routes.projects.index} filters={filters} />
        </AppLayout>
    );
}

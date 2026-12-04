import { usePage } from '@inertiajs/react';
import { Trash2 } from 'lucide-react';

import { ConfirmButton } from '@/components/confirm-button';
import { PageHeader } from '@/components/page-header';
import { StatusBadge } from '@/components/status-badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useOrganization } from '@/hooks/use-organization';
import { useServices } from '@/hooks/use-services';
import { useTransition } from '@/hooks/use-transition';
import AppLayout from '@/layouts/app-layout';
import { transitionTo } from '@/lib/domain/status-transitions';
import type { ProjectsShowProps } from '@/lib/interfaces/pages';
import { formatDate } from '@/lib/utils/format';

export default function Show({ project }: ProjectsShowProps) {
    const { organization, can, routes } = useOrganization();
    const services = useServices();
    const { errors } = usePage().props;
    const transition = useTransition();
    const editable = can('manage_projects');

    return (
        <AppLayout
            title={project.name}
            breadcrumbs={[
                { title: organization?.name ?? '', href: routes.dashboard },
                { title: 'Projects', href: routes.projects.index },
                { title: project.name },
            ]}
        >
            <PageHeader
                title={
                    <span className="flex items-center gap-3">
                        {project.name} <StatusBadge status={project.status} />
                    </span>
                }
                description={`Started ${formatDate(project.createdAt)}`}
                actions={
                    editable && (
                        <>
                            {project.nextStatuses.map((status) => (
                                <Button
                                    key={status}
                                    variant="outline"
                                    onClick={() =>
                                        transition(status, project.name, () =>
                                            services.projects.changeStatus(project.id, status),
                                        )
                                    }
                                >
                                    {transitionTo(status, project.name).label}
                                </Button>
                            ))}
                            <ConfirmButton
                                confirm={{
                                    title: `Delete ${project.name}?`,
                                    description: 'Its name becomes free for a new project.',
                                    confirmLabel: 'Delete project',
                                    destructive: true,
                                }}
                                onConfirm={() => services.projects.remove(project.id)}
                            >
                                <Trash2 /> Delete
                            </ConfirmButton>
                        </>
                    )
                }
            />
            {typeof errors?.status === 'string' && <p className="text-sm text-destructive">{errors.status}</p>}

            <Card>
                <CardHeader>
                    <CardTitle>Description</CardTitle>
                    <CardDescription>
                        Draft → Active → Archived. An archived project can be reactivated, never returned to draft.
                    </CardDescription>
                </CardHeader>
                <CardContent className="whitespace-pre-line">{project.description ?? 'No description.'}</CardContent>
            </Card>
        </AppLayout>
    );
}

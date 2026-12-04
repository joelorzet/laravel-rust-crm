export type ProjectStatus = 'draft' | 'active' | 'archived';

export interface Project {
    id: string;
    name: string;
    description: string | null;
    status: ProjectStatus;
    nextStatuses: ProjectStatus[];
    createdAt: string;
}

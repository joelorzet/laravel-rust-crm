import type { ProjectStatus } from '@/lib/domain/project';
import type { HttpClient } from '@/lib/services/http-client';
import type { Routes } from '@/lib/services/routes';

export class ProjectsService {
    constructor(
        private readonly http: HttpClient,
        private readonly routes: Routes,
    ) {}

    changeStatus(id: string, status: ProjectStatus): void {
        this.http.put(this.routes.projects.status(id), { status });
    }

    remove(id: string): void {
        this.http.delete(this.routes.projects.show(id));
    }
}

import type { Role } from '@/lib/domain/organization';
import type { HttpClient } from '@/lib/services/http-client';
import type { Routes } from '@/lib/services/routes';

export class MembersService {
    constructor(
        private readonly http: HttpClient,
        private readonly routes: Routes,
    ) {}

    changeRole(userId: number, role: Role): void {
        this.http.put(this.routes.members.show(userId), { role });
    }

    remove(userId: number): void {
        this.http.delete(this.routes.members.show(userId));
    }
}

import type { Role } from '@/lib/domain/organization';

export interface Member {
    userId: number;
    name: string;
    email: string;
    role: Role;
    joinedAt: string;
    isYou: boolean;
}

export type CustomerStatus = 'lead' | 'active' | 'churned';

export interface Customer {
    id: string;
    name: string;
    email: string | null;
    phone: string | null;
    company: string | null;
    notes: string | null;
    status: CustomerStatus;
    createdAt: string;
}

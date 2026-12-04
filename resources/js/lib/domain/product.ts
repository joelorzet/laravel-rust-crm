export type ProductStatus = 'draft' | 'active' | 'archived';

export interface Product {
    id: string;
    name: string;
    sku: string;
    description: string | null;
    priceCents: number;
    status: ProductStatus;
    nextStatuses: ProductStatus[];
    createdAt: string;
}

/** A product as a new order offers it. */
export interface ProductChoice {
    id: string;
    name: string;
    sku: string;
    priceCents: number;
}

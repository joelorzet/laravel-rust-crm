export type OrderStatus = 'draft' | 'placed' | 'paid' | 'fulfilled' | 'cancelled';

export interface OrderItem {
    productId: string;
    productName: string;
    unitPriceCents: number;
    quantity: number;
    subtotalCents: number;
}

export interface Order {
    id: string;
    number: number;
    customerId: string;
    customerName: string;
    status: OrderStatus;
    nextStatuses: OrderStatus[];
    totalCents: number;
    items: OrderItem[];
    createdAt: string;
}

/** A line being written on a new order, named as the server expects it. */
export interface OrderLine {
    product_id: string;
    quantity: number;
}

export interface NewOrder {
    customer_id: string;
    items: OrderLine[];
}

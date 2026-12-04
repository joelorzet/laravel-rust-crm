const money = new Intl.NumberFormat(undefined, { style: 'currency', currency: 'USD' });

export function formatMoney(cents: number): string {
    return money.format(cents / 100);
}

export function formatDate(timestamp: string): string {
    return new Date(timestamp).toLocaleDateString(undefined, { dateStyle: 'medium' });
}

export function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((word) => word[0]?.toUpperCase())
        .join('');
}

export function capitalize(text: string): string {
    return text.charAt(0).toUpperCase() + text.slice(1);
}

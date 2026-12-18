export function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase() ?? '')
        .join('');
}

export function firstName(name: string): string {
    return name.split(/\s+/).filter(Boolean)[0] ?? name;
}

const QUARTER_NAMES = ['First', 'Second', 'Third', 'Fourth'];

export function quarterName(quarter: number): string {
    return QUARTER_NAMES[quarter - 1] ?? `Q${quarter}`;
}

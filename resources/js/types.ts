export interface AuthUser {
    id: number;
    name: string;
    email: string;
}

export interface SharedPageProps {
    auth: { user: AuthUser | null };
    status: string | null;
    errors: Record<string, string>;
    [key: string]: unknown;
}

import { Form, Link, usePage } from '@inertiajs/react';
import { BookOpen, FileText, LayoutGrid, LogOut, Table2 } from 'lucide-react';
import type { ReactNode } from 'react';

import { initials } from '../../lib/format';
import type { AuthUser } from '../../types';
import { Logo } from '../marketing/Logo';
import type { Encoding } from './types';

interface WorkspaceShellProps {
    user: AuthUser;
    encoding?: Encoding;
    hasClasses: boolean;
    wide?: boolean;
    children: ReactNode;
}

const navItems = [
    { label: 'Overview', href: '/dashboard', icon: LayoutGrid, anchor: false },
    { label: 'Classes', href: '/dashboard#classes', icon: BookOpen, anchor: true },
    { label: 'Gradebook', href: '/dashboard#gradebook', icon: Table2, anchor: true },
    { label: 'Report cards', href: '/report-cards', icon: FileText, anchor: false },
];

const activeNavClass =
    'flex items-center gap-2.5 rounded-[6px] border border-line bg-white px-2.5 py-2 text-[12.5px] font-medium text-ink shadow-[0_1px_1px_rgba(32,37,31,0.03)]';
const linkNavClass =
    'flex items-center gap-2.5 rounded-[6px] border border-transparent px-2.5 py-2 text-[12.5px] text-muted transition-colors duration-150 hover:bg-white/80 hover:text-ink';
const disabledNavClass =
    'flex items-center gap-2.5 rounded-[6px] border border-transparent px-2.5 py-2 text-[12.5px] text-muted/45';

function SignOutButton({ className = '' }: { className?: string }) {
    return (
        <Form action="/logout" method="post">
            {({ processing }) => (
                <button
                    type="submit"
                    disabled={processing}
                    aria-label="Sign out"
                    title="Sign out"
                    className={`flex size-8 shrink-0 items-center justify-center rounded-[6px] text-muted transition-colors duration-150 hover:bg-white hover:text-ink disabled:opacity-50 ${className}`}
                >
                    <LogOut className="size-4" strokeWidth={1.75} />
                </button>
            )}
        </Form>
    );
}

export function WorkspaceShell({ user, encoding, hasClasses, wide = false, children }: WorkspaceShellProps) {
    const { url } = usePage();
    const currentPath = url.split(/[?#]/)[0];

    return (
        <div className="min-h-screen bg-paper lg:grid lg:grid-cols-[236px_minmax(0,1fr)] print:block print:min-h-0 print:bg-white">
            <aside className="sticky top-0 hidden h-screen flex-col overflow-y-auto border-r border-line bg-[#FBFBF8] px-4 py-5 lg:flex print:hidden">
                <div className="px-1.5">
                    <Logo />
                </div>

                <nav aria-label="Workspace" className="mt-8">
                    <p className="px-2.5 font-mono text-[9px] uppercase tracking-[0.14em] text-muted">Workspace</p>
                    <ul className="mt-2 space-y-0.5">
                        {navItems.map((item) => {
                            const active = !item.anchor && currentPath === item.href;
                            const disabled = item.anchor && !hasClasses;

                            return (
                                <li key={item.label}>
                                    {active ? (
                                        <Link href={item.href} aria-current="page" className={activeNavClass}>
                                            <item.icon className="size-4" strokeWidth={1.75} />
                                            {item.label}
                                        </Link>
                                    ) : disabled ? (
                                        <span aria-disabled="true" className={disabledNavClass}>
                                            <item.icon className="size-4" strokeWidth={1.75} />
                                            {item.label}
                                        </span>
                                    ) : item.anchor ? (
                                        <a href={item.href} className={linkNavClass}>
                                            <item.icon className="size-4" strokeWidth={1.75} />
                                            {item.label}
                                        </a>
                                    ) : (
                                        <Link href={item.href} className={linkNavClass}>
                                            <item.icon className="size-4" strokeWidth={1.75} />
                                            {item.label}
                                        </Link>
                                    )}
                                </li>
                            );
                        })}
                    </ul>
                </nav>

                <div className="mt-auto space-y-4">
                    {encoding ? (
                        <div className="rounded-[8px] border border-line bg-white p-3.5">
                            <div className="flex items-center justify-between gap-2">
                                <span className="font-mono text-[9px] uppercase tracking-[0.12em] text-muted">
                                    Q{encoding.quarter} encoding
                                </span>
                                <span className="font-mono text-[10.5px] text-accent">{encoding.percent}%</span>
                            </div>
                            <div className="mt-2.5 h-1 overflow-hidden rounded-full bg-[#EDEFE8]">
                                <div
                                    className="h-full rounded-full bg-accent transition-[width] duration-300"
                                    style={{ width: `${encoding.percent}%` }}
                                />
                            </div>
                            <p className="mt-2.5 text-[11.5px] leading-snug text-muted">
                                {encoding.completed} of {encoding.total} students complete
                            </p>
                        </div>
                    ) : null}

                    <div className="flex items-center gap-2.5 border-t border-line px-1 pt-4">
                        <span className="flex size-8 shrink-0 items-center justify-center rounded-full bg-accent-soft font-mono text-[10px] font-medium text-accent">
                            {initials(user.name)}
                        </span>
                        <div className="min-w-0 flex-1">
                            <p className="truncate text-[12.5px] font-medium text-ink">{user.name}</p>
                            <p className="truncate text-[11px] text-muted">{user.email}</p>
                        </div>
                        <SignOutButton />
                    </div>
                </div>
            </aside>

            <div className="min-w-0">
                <header className="sticky top-0 z-40 flex h-14 items-center justify-between gap-4 border-b border-line bg-paper px-5 sm:px-8 lg:hidden print:hidden">
                    <Logo />
                    <div className="flex items-center gap-1.5">
                        <Link
                            href="/dashboard"
                            aria-label="Overview"
                            title="Overview"
                            aria-current={currentPath === '/dashboard' ? 'page' : undefined}
                            className={`flex size-8 items-center justify-center rounded-[6px] transition-colors duration-150 ${
                                currentPath === '/dashboard'
                                    ? 'border border-line bg-white text-ink'
                                    : 'text-muted hover:bg-white hover:text-ink'
                            }`}
                        >
                            <LayoutGrid className="size-4" strokeWidth={1.75} />
                        </Link>
                        <Link
                            href="/report-cards"
                            aria-label="Report cards"
                            title="Report cards"
                            aria-current={currentPath === '/report-cards' ? 'page' : undefined}
                            className={`flex size-8 items-center justify-center rounded-[6px] transition-colors duration-150 ${
                                currentPath === '/report-cards'
                                    ? 'border border-line bg-white text-ink'
                                    : 'text-muted hover:bg-white hover:text-ink'
                            }`}
                        >
                            <FileText className="size-4" strokeWidth={1.75} />
                        </Link>
                        <span aria-hidden="true" className="mx-1 h-5 w-px bg-line" />
                        <span className="flex size-8 items-center justify-center rounded-full bg-accent-soft font-mono text-[10px] font-medium text-accent">
                            {initials(user.name)}
                        </span>
                        <SignOutButton />
                    </div>
                </header>

                <main
                    className={`mx-auto w-full px-5 pb-16 pt-7 sm:px-8 lg:px-10 lg:pb-20 lg:pt-10 print:max-w-none print:p-0 ${
                        wide ? 'max-w-[1520px]' : 'max-w-[1080px]'
                    }`}
                >
                    {children}
                </main>
            </div>
        </div>
    );
}

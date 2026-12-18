import { Link, usePage } from '@inertiajs/react';
import { Menu, X } from 'lucide-react';
import { useState } from 'react';

import type { SharedPageProps } from '../../types';
import { Container } from './Container';
import { CtaLink } from './CtaLink';
import { Logo } from './Logo';

const navLinks = [
    { label: 'Features', href: '#features' },
    { label: 'How it works', href: '#how-it-works' },
    { label: 'About', href: '#about' },
];

export function SiteHeader() {
    const [menuOpen, setMenuOpen] = useState(false);
    const user = usePage<SharedPageProps>().props.auth.user;

    return (
        <header className="sticky top-0 z-50 border-b border-line bg-paper">
            <Container>
                <div className="flex h-16 items-center justify-between gap-6">
                    <Logo />

                    <nav aria-label="Primary" className="hidden items-center gap-7 md:flex">
                        {navLinks.map((link) => (
                            <a
                                key={link.href}
                                href={link.href}
                                className="text-[13px] text-muted transition-colors duration-150 hover:text-ink"
                            >
                                {link.label}
                            </a>
                        ))}
                    </nav>

                    <div className="flex items-center gap-4 sm:gap-5">
                        {user ? (
                            <CtaLink href="/dashboard" className="h-9 px-4 text-[13px]">
                                Open dashboard
                            </CtaLink>
                        ) : (
                            <>
                                <Link
                                    href="/login"
                                    className="hidden text-[13px] font-medium text-ink transition-colors duration-150 hover:text-accent sm:block"
                                >
                                    Sign in
                                </Link>
                                <CtaLink href="/register" className="h-9 px-4 text-[13px]">
                                    Get started
                                </CtaLink>
                            </>
                        )}
                        <button
                            type="button"
                            onClick={() => setMenuOpen((open) => !open)}
                            aria-expanded={menuOpen}
                            aria-controls="mobile-nav"
                            aria-label={menuOpen ? 'Close menu' : 'Open menu'}
                            className="-mr-1 flex size-9 items-center justify-center rounded-[6px] text-ink md:hidden"
                        >
                            {menuOpen ? (
                                <X className="size-5" strokeWidth={1.75} />
                            ) : (
                                <Menu className="size-5" strokeWidth={1.75} />
                            )}
                        </button>
                    </div>
                </div>
            </Container>

            {menuOpen ? (
                <div id="mobile-nav" className="border-t border-line bg-paper md:hidden">
                    <Container className="py-3">
                        <nav aria-label="Mobile" className="flex flex-col">
                            {navLinks.map((link) => (
                                <a
                                    key={link.href}
                                    href={link.href}
                                    onClick={() => setMenuOpen(false)}
                                    className="border-b border-line/70 py-3 text-[14px] text-ink-soft last:border-0"
                                >
                                    {link.label}
                                </a>
                            ))}
                        </nav>
                        {user ? (
                            <Link
                                href="/dashboard"
                                onClick={() => setMenuOpen(false)}
                                className="mt-3 flex h-10 items-center justify-center rounded-[6px] border border-line-strong bg-white text-[13.5px] font-medium text-ink"
                            >
                                Open dashboard
                            </Link>
                        ) : (
                            <Link
                                href="/login"
                                onClick={() => setMenuOpen(false)}
                                className="mt-3 flex h-10 items-center justify-center rounded-[6px] border border-line-strong bg-white text-[13.5px] font-medium text-ink"
                            >
                                Sign in
                            </Link>
                        )}
                    </Container>
                </div>
            ) : null}
        </header>
    );
}

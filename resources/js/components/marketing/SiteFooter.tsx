import { Container } from './Container';
import { Logo } from './Logo';

const footerGroups = [
    {
        title: 'Product',
        links: [
            { label: 'Features', href: '#features' },
            { label: 'How it works', href: '#how-it-works' },
            { label: 'Gradebook', href: '#features' },
            { label: 'Report cards', href: '#features' },
        ],
    },
    {
        title: 'Company',
        links: [
            { label: 'About', href: '#about' },
            { label: 'Privacy Policy', href: '#' },
            { label: 'Terms of Service', href: '#' },
        ],
    },
];

export function SiteFooter() {
    return (
        <footer className="bg-paper">
            <Container className="py-14 sm:py-16">
                <div className="grid gap-10 sm:grid-cols-2 lg:grid-cols-[1.7fr_1fr_1fr] lg:gap-16">
                    <div>
                        <Logo />
                        <p className="mt-4 max-w-[36ch] text-[13.5px] leading-[1.7] text-muted">
                            A focused workspace for teachers — class records, grades, report cards, and rankings in one
                            place.
                        </p>
                        <p className="mt-5 font-mono text-[10px] uppercase tracking-[0.14em] text-muted">
                            S.Y. 2025–2026
                        </p>
                    </div>

                    {footerGroups.map((group) => (
                        <div key={group.title}>
                            <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-muted">
                                {group.title}
                            </p>
                            <ul className="mt-4 space-y-2.5">
                                {group.links.map((link) => (
                                    <li key={link.label}>
                                        <a
                                            href={link.href}
                                            className="text-[13.5px] text-ink-soft transition-colors duration-150 hover:text-accent"
                                        >
                                            {link.label}
                                        </a>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    ))}
                </div>

                <div className="mt-12 flex flex-col gap-3 border-t border-line pt-6 sm:flex-row sm:items-center sm:justify-between">
                    <p className="font-mono text-[10.5px] text-muted">© 2026 Klase. All rights reserved.</p>
                    <p className="font-mono text-[10.5px] text-muted">Made for teachers · Philippines</p>
                </div>
            </Container>
        </footer>
    );
}

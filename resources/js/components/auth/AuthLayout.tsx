import { Link } from '@inertiajs/react';
import { ArrowLeft, Check } from 'lucide-react';
import type { ReactNode } from 'react';

import { Logo } from '../marketing/Logo';

const highlights = [
    'Gradebook with WW 30% · PT 50% · QE 20% weights',
    'Class averages, rankings, and pending work at a glance',
    'Report cards ready for every student in the section',
];

interface AuthLayoutProps {
    title: string;
    description: string;
    children: ReactNode;
    footer: ReactNode;
}

export function AuthLayout({ title, description, children, footer }: AuthLayoutProps) {
    return (
        <div className="min-h-screen bg-paper lg:grid lg:grid-cols-[0.95fr_1.05fr]">
            <aside className="hidden flex-col justify-between bg-accent-deep px-12 py-12 text-white lg:flex xl:px-16">
                <Link href="/" aria-label="Klase - home" className="inline-flex items-baseline self-start">
                    <span className="font-display text-[19px] font-bold leading-none tracking-[-0.05em] text-white">
                        Klase
                    </span>
                    <span className="font-display text-[19px] font-bold leading-none text-[#a9c3af]">.</span>
                </Link>

                <div className="max-w-[31ch]">
                    <p className="flex items-center gap-2.5 font-mono text-[10px] uppercase tracking-[0.18em] text-[#a9c3af]">
                        <span aria-hidden="true" className="h-px w-5 bg-[#a9c3af]/50" />
                        Academic records for teachers
                    </p>
                    <p className="mt-6 font-display text-[38px] font-semibold leading-[1.06] tracking-[-0.04em] text-white xl:text-[44px]">
                        Your classes. Your records.{' '}
                        <span className="block font-serif font-normal italic tracking-[-0.01em] text-[#d5e2d2]">
                            All in order.
                        </span>
                    </p>
                    <ul className="mt-9 space-y-3.5 border-t border-white/15 pt-8">
                        {highlights.map((item) => (
                            <li
                                key={item}
                                className="flex items-start gap-3 text-[13.5px] leading-[1.6] text-[#c4d2c4]"
                            >
                                <Check className="mt-0.5 size-4 shrink-0 text-[#a9c3af]" strokeWidth={2} />
                                {item}
                            </li>
                        ))}
                    </ul>
                </div>

                <p className="font-mono text-[10px] uppercase tracking-[0.14em] text-[#a9c3af]">
                    S.Y. 2025–2026 · Gradebook · Report cards · Rankings
                </p>
            </aside>

            <main className="flex min-h-screen flex-col px-5 py-6 sm:px-8 lg:px-14 lg:py-10 xl:px-20">
                <div className="flex items-center justify-between gap-4">
                    <div className="lg:hidden">
                        <Logo />
                    </div>
                    <Link
                        href="/"
                        className="ml-auto inline-flex items-center gap-1.5 text-[12.5px] text-muted transition-colors duration-150 hover:text-ink"
                    >
                        <ArrowLeft className="size-3.5" strokeWidth={1.75} />
                        Back to home
                    </Link>
                </div>

                <div className="flex flex-1 items-center justify-center py-10 sm:py-12">
                    <div className="w-full max-w-[400px]">
                        <h1 className="font-display text-[30px] font-semibold leading-[1.1] tracking-[-0.035em] text-ink sm:text-[34px]">
                            {title}
                        </h1>
                        <p className="mt-2.5 text-[14px] leading-[1.65] text-muted">{description}</p>

                        <div className="mt-8">{children}</div>

                        <div className="mt-8 border-t border-line pt-6 text-[13px] text-muted">{footer}</div>
                    </div>
                </div>

                <p className="text-center font-mono text-[9.5px] uppercase tracking-[0.12em] text-muted lg:text-left">
                    Built for teachers · Philippines
                </p>
            </main>
        </div>
    );
}

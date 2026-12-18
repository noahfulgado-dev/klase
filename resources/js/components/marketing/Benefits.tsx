import { Calculator, FileDown, FolderOpen, Printer, Search } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

import { Container } from './Container';

const benefits: { title: string; description: string; icon: LucideIcon }[] = [
    {
        title: 'Less manual computation',
        description: 'Weighted grades are calculated as you encode, with no separate calculator.',
        icon: Calculator,
    },
    {
        title: 'Organized academic records',
        description: 'Classes, sections, and quarters follow one consistent structure.',
        icon: FolderOpen,
    },
    {
        title: 'Faster report card preparation',
        description: "Generate a full section's cards from the gradebook you already keep.",
        icon: FileDown,
    },
    {
        title: 'Easy access to student information',
        description: 'Search any student and see their record across subjects and quarters.',
        icon: Search,
    },
    {
        title: 'Exportable and printable reports',
        description: 'Download PDFs and spreadsheets ready for filing or submission.',
        icon: Printer,
    },
];

export function Benefits() {
    return (
        <section id="about" className="scroll-mt-20 border-b border-line">
            <Container className="py-20 sm:py-24 lg:py-28">
                <div className="grid gap-10 lg:grid-cols-[0.92fr_1.08fr] lg:gap-20">
                    <div>
                        <p className="flex items-center gap-2.5 font-mono text-[10.5px] uppercase tracking-[0.18em] text-accent">
                            <span aria-hidden="true" className="h-px w-5 bg-accent/40" />
                            03 — About
                        </p>
                        <h2 className="mt-4 max-w-[16ch] text-balance font-display text-[30px] font-semibold leading-[1.1] tracking-[-0.035em] text-ink sm:text-[36px]">
                            Built around the way teachers actually work.
                        </h2>
                        <p className="mt-5 max-w-[42ch] text-[14.5px] leading-[1.7] text-muted">
                            Klase is not a student portal or a school-wide system. It is a focused workspace for the
                            teacher — the person who keeps the records, computes the grades, and prepares the cards.
                        </p>

                        <div className="mt-8 max-w-[38ch] rounded-[8px] border border-line bg-white p-4">
                            <p className="font-mono text-[9px] uppercase tracking-[0.14em] text-muted">
                                One class record
                            </p>
                            <p className="mt-2 text-[13px] leading-[1.6] text-ink-soft">
                                Quarters stay linked to the same section, so a correction in the gradebook carries
                                through to every report.
                            </p>
                        </div>
                    </div>

                    <ul className="border-t border-line">
                        {benefits.map((benefit) => (
                            <li
                                key={benefit.title}
                                className="flex gap-4 border-b border-line py-5 first:pt-6 last:pb-0"
                            >
                                <span className="mt-0.5 flex size-7 shrink-0 items-center justify-center rounded-[6px] bg-accent-soft text-accent">
                                    <benefit.icon className="size-3.5" strokeWidth={1.75} />
                                </span>
                                <div>
                                    <h3 className="font-display text-[15px] font-semibold tracking-[-0.015em] text-ink">
                                        {benefit.title}
                                    </h3>
                                    <p className="mt-1 text-[13px] leading-[1.6] text-muted">{benefit.description}</p>
                                </div>
                            </li>
                        ))}
                    </ul>
                </div>
            </Container>
        </section>
    );
}

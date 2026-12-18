import { ArrowRight, Clock, FileDown, SlidersHorizontal } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

import { Container } from './Container';
import { SectionHeading } from './SectionHeading';

const steps: { number: string; title: string; description: string; meta: string; icon: LucideIcon }[] = [
    {
        number: '01',
        title: 'Set up your classes',
        description: 'Create classes, add sections, and organize your students.',
        meta: 'About five minutes',
        icon: Clock,
    },
    {
        number: '02',
        title: 'Manage your grades',
        description: 'Encode student grades and let the system handle calculations.',
        meta: 'Weights are configurable',
        icon: SlidersHorizontal,
    },
    {
        number: '03',
        title: 'Generate academic records',
        description: 'Generate report cards, review rankings, and export records.',
        meta: 'PDF and spreadsheet',
        icon: FileDown,
    },
];

export function HowItWorks() {
    return (
        <section id="how-it-works" className="scroll-mt-20 border-b border-line">
            <Container className="py-20 sm:py-24 lg:py-28">
                <SectionHeading
                    label="02 — How it works"
                    title="From class list to report card in three steps."
                    description="Set up your classes once, then carry the same records through every grading period."
                />

                <ol className="mt-12 grid border-t border-line md:grid-cols-3">
                    {steps.map((step, index) => (
                        <li
                            key={step.number}
                            className={`border-b border-line py-7 last:border-b-0 md:border-b-0 md:border-r ${
                                index === 0 ? 'md:pr-8' : index === 1 ? 'md:px-8' : 'md:border-r-0 md:pl-8'
                            }`}
                        >
                            <span className="font-mono text-[11px] tracking-[0.12em] text-accent">{step.number}</span>
                            <h3 className="mt-5 font-display text-[19px] font-semibold tracking-[-0.025em] text-ink">
                                {step.title}
                            </h3>
                            <p className="mt-2.5 max-w-[32ch] text-[13.5px] leading-[1.65] text-muted">
                                {step.description}
                            </p>
                            <p className="mt-5 flex items-center gap-1.5 font-mono text-[9px] uppercase tracking-[0.1em] text-muted">
                                <step.icon className="size-3 text-accent" strokeWidth={2} />
                                {step.meta}
                            </p>
                        </li>
                    ))}
                </ol>

                <div className="mt-10 flex flex-wrap items-center justify-between gap-4 border-t border-line pt-6">
                    <p className="max-w-[46ch] text-[13px] leading-[1.6] text-muted">
                        Everything is saved to the same class record, so a correction in the gradebook updates the
                        report card and the rankings.
                    </p>
                    <a
                        href="#get-started"
                        className="inline-flex items-center gap-1.5 text-[13px] font-medium text-accent transition-colors duration-150 hover:text-accent-deep"
                    >
                        Start with your first class
                        <ArrowRight className="size-3.5" strokeWidth={2} />
                    </a>
                </div>
            </Container>
        </section>
    );
}

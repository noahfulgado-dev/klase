import { usePage } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';

import type { SharedPageProps } from '../../types';
import { Container } from './Container';
import { CtaLink } from './CtaLink';

export function FinalCta() {
    const user = usePage<SharedPageProps>().props.auth.user;

    return (
        <section id="get-started" className="scroll-mt-20 bg-accent-deep text-white">
            <Container className="py-20 sm:py-24 lg:py-28">
                <div className="grid gap-10 lg:grid-cols-[1.25fr_0.75fr] lg:items-end lg:gap-16">
                    <div>
                        <p className="flex items-center gap-2.5 font-mono text-[10.5px] uppercase tracking-[0.18em] text-[#a9c3af]">
                            <span aria-hidden="true" className="h-px w-5 bg-[#a9c3af]/50" />
                            04 - Get started
                        </p>
                        <h2 className="mt-5 max-w-[19ch] text-balance font-display text-[32px] font-semibold leading-[1.08] tracking-[-0.035em] text-white sm:text-[42px]">
                            Spend less time organizing records.{' '}
                            <span className="font-serif font-normal italic tracking-[-0.01em] text-[#d5e2d2]">
                                More time teaching.
                            </span>
                        </h2>
                    </div>

                    <div className="lg:pb-1">
                        <p className="max-w-[34ch] text-[14.5px] leading-[1.7] text-[#c4d2c4]">
                            Bring your classroom records together in one organized workspace.
                        </p>
                        <div className="mt-6 flex flex-wrap items-center gap-x-5 gap-y-3">
                            <CtaLink href={user ? '/dashboard' : '/register'} variant="inverse" className="h-11">
                                {user ? 'Open dashboard' : 'Get started'}
                                <ArrowRight className="size-4" strokeWidth={1.75} />
                            </CtaLink>
                            <span className="font-mono text-[9.5px] uppercase tracking-[0.12em] text-[#a9c3af]">
                                Set up in minutes
                            </span>
                        </div>
                    </div>
                </div>
            </Container>
        </section>
    );
}

import { usePage } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';

import type { SharedPageProps } from '../../types';
import { Container } from './Container';
import { CtaLink } from './CtaLink';
import { ProductPreview } from './ProductPreview';

export function Hero() {
    const user = usePage<SharedPageProps>().props.auth.user;

    return (
        <section className="border-b border-line">
            <Container className="pb-14 pt-12 sm:pb-16 sm:pt-16 lg:pb-20 lg:pt-20">
                <p className="flex items-center gap-2.5 font-mono text-[10.5px] uppercase tracking-[0.18em] text-accent">
                    <span aria-hidden="true" className="h-px w-5 bg-accent/40" />
                    Academic records for teachers
                </p>

                <h1 className="mt-6 max-w-[22ch] font-display text-[40px] font-semibold leading-[1.03] tracking-[-0.045em] text-ink sm:text-[54px] lg:text-[66px]">
                    <span className="block">Your classes. Your records.</span>
                    <span className="block font-serif font-normal italic tracking-[-0.015em] text-accent">
                        All in order.
                    </span>
                </h1>

                <div className="mt-9 flex flex-col gap-7 border-t border-line pt-8 lg:mt-11 lg:flex-row lg:items-start lg:justify-between lg:gap-16">
                    <p className="max-w-[47ch] text-[16px] leading-[1.7] text-muted sm:text-[17px]">
                        A simpler way to manage student records, calculate grades, generate report cards, and keep track
                        of classroom performance.
                    </p>

                    <div className="flex flex-col gap-3.5 lg:shrink-0">
                        <div className="flex flex-wrap items-center gap-2.5">
                            <CtaLink href={user ? '/dashboard' : '/register'} className="h-11">
                                {user ? 'Open dashboard' : 'Get started'}
                                <ArrowRight className="size-4" strokeWidth={1.75} />
                            </CtaLink>
                            <CtaLink href="#features" variant="secondary" className="h-11">
                                Explore features
                            </CtaLink>
                        </div>
                        <p className="font-mono text-[9.5px] uppercase tracking-[0.12em] text-muted">
                            Set up in minutes · No spreadsheets
                        </p>
                    </div>
                </div>

                <div className="mt-12 sm:mt-14 lg:mt-16">
                    <ProductPreview />
                </div>
            </Container>
        </section>
    );
}

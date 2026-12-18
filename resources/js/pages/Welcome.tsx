import { Head } from '@inertiajs/react';

import { Benefits } from '../components/marketing/Benefits';
import { Features } from '../components/marketing/Features';
import { FinalCta } from '../components/marketing/FinalCta';
import { Hero } from '../components/marketing/Hero';
import { HowItWorks } from '../components/marketing/HowItWorks';
import { SiteFooter } from '../components/marketing/SiteFooter';
import { SiteHeader } from '../components/marketing/SiteHeader';

const description =
    'A simpler way to manage student records, calculate grades, generate report cards, and keep track of classroom performance.';

export default function Welcome() {
    return (
        <>
            <Head title="Klase — Academic records for teachers">
                <meta name="description" content={description} />
            </Head>

            <a
                href="#main"
                className="fixed left-4 top-4 z-[60] -translate-y-24 rounded-[6px] border border-line bg-white px-4 py-2 text-[13px] font-medium text-ink shadow-sm transition-transform duration-150 focus:translate-y-0"
            >
                Skip to content
            </a>

            <div className="min-h-screen bg-paper">
                <SiteHeader />
                <main id="main">
                    <Hero />
                    <Features />
                    <HowItWorks />
                    <Benefits />
                    <FinalCta />
                </main>
                <SiteFooter />
            </div>
        </>
    );
}

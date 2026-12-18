import { BookOpen, ClipboardList, TrendingDown, TrendingUp, Users } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

import type { DashboardStats } from './types';

type Tone = 'neutral' | 'warn' | 'positive';

const metaTone: Record<Tone, string> = {
    neutral: 'text-muted',
    warn: 'text-warn',
    positive: 'text-accent',
};

interface Card {
    label: string;
    value: string;
    meta: string;
    icon: LucideIcon;
    tone: Tone;
}

interface StatCardsProps {
    stats: DashboardStats;
    quarter: number;
    schoolYear: string;
}

export function StatCards({ stats, quarter, schoolYear }: StatCardsProps) {
    const delta = stats.averageDelta;

    let deltaMeta = `Q${quarter} completed grades`;
    if (delta !== null && quarter > 1) {
        const sign = delta > 0 ? '+' : delta < 0 ? '−' : '';
        deltaMeta = `${sign}${Math.abs(delta).toFixed(1)} vs. Q${quarter - 1}`;
    }

    let averageTone: Tone = 'neutral';
    if (delta !== null && delta > 0) averageTone = 'positive';
    if (delta !== null && delta < 0) averageTone = 'warn';

    const cards: Card[] = [
        {
            label: 'Total students',
            value: String(stats.students),
            meta: stats.classes === 1 ? 'Across 1 class' : `Across ${stats.classes} classes`,
            icon: Users,
            tone: 'neutral',
        },
        {
            label: 'Classes',
            value: String(stats.classes),
            meta: schoolYear,
            icon: BookOpen,
            tone: 'neutral',
        },
        {
            label: 'Pending grades',
            value: String(stats.pending),
            meta: stats.pending === 0 ? 'All grades encoded' : `Missing scores in Q${quarter}`,
            icon: ClipboardList,
            tone: stats.pending === 0 ? 'positive' : 'warn',
        },
        {
            label: 'Class average',
            value: stats.average === null ? '—' : stats.average.toFixed(1),
            meta: deltaMeta,
            icon: delta !== null && delta < 0 ? TrendingDown : TrendingUp,
            tone: averageTone,
        },
    ];

    return (
        <section aria-label="Summary">
            <div className="grid grid-cols-2 gap-3 lg:grid-cols-4 lg:gap-4">
                {cards.map((card) => (
                    <div key={card.label} className="rounded-[10px] border border-line bg-white p-4 sm:p-5">
                        <div className="flex items-start justify-between gap-2">
                            <p className="text-[10px] font-semibold uppercase tracking-[0.1em] text-muted">
                                {card.label}
                            </p>
                            <card.icon className="size-4 shrink-0 text-muted/70" strokeWidth={1.75} />
                        </div>
                        <p className="mt-3 font-mono text-[28px] font-medium leading-none tracking-[-0.03em] text-ink sm:text-[32px]">
                            {card.value}
                        </p>
                        <p className={`mt-2.5 text-[11px] leading-snug ${metaTone[card.tone]}`}>{card.meta}</p>
                    </div>
                ))}
            </div>
        </section>
    );
}

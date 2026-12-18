import {
    BookOpen,
    CheckCircle2,
    ClipboardList,
    Clock,
    FileText,
    LayoutGrid,
    Table2,
    TrendingUp,
    Trophy,
    Users,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

const metaTone = {
    muted: 'text-muted',
    warn: 'text-warn',
    positive: 'text-accent',
} as const;

type Stat = {
    label: string;
    value: string;
    meta: string;
    icon: LucideIcon;
    tone?: keyof typeof metaTone;
};

const summary: Stat[] = [
    { label: 'Total students', value: '42', meta: '3 added this month', icon: Users },
    { label: 'Classes', value: '5', meta: 'Grade 9 · 4 sections', icon: BookOpen },
    { label: 'Pending grades', value: '12', meta: 'Due Friday', icon: ClipboardList, tone: 'warn' },
    { label: 'Class average', value: '89.4', meta: '+1.2 vs. Q1', icon: TrendingUp, tone: 'positive' },
];

const students = [
    {
        name: 'Maria Santos',
        initials: 'MS',
        written: 92,
        performance: 94,
        exam: 90,
        final: 92,
        descriptor: 'Outstanding',
    },
    {
        name: 'John Reyes',
        initials: 'JR',
        written: 85,
        performance: 89,
        exam: 87,
        final: 87,
        descriptor: 'Very satisfactory',
        note: '1 grade missing',
    },
    {
        name: 'Angela Cruz',
        initials: 'AC',
        written: 95,
        performance: 93,
        exam: 96,
        final: 95,
        descriptor: 'Outstanding',
    },
    {
        name: 'Mark Dela Peña',
        initials: 'MD',
        written: 88,
        performance: 86,
        exam: 90,
        final: 88,
        descriptor: 'Very satisfactory',
    },
];

const sidebar: { label: string; icon: LucideIcon; active?: boolean; badge?: string }[] = [
    { label: 'Overview', icon: LayoutGrid },
    { label: 'Classes', icon: BookOpen },
    { label: 'Gradebook', icon: Table2, active: true, badge: '12' },
    { label: 'Students', icon: Users },
    { label: 'Report cards', icon: FileText },
    { label: 'Rankings', icon: Trophy },
];

export function ProductPreview() {
    return (
        <figure className="m-0">
            <div className="overflow-hidden rounded-[10px] border border-line-strong bg-white shadow-[0_1px_2px_rgba(32,37,31,0.05),0_28px_60px_-40px_rgba(32,37,31,0.35)]">
                <div className="flex items-center justify-between gap-4 border-b border-line px-3.5 py-2.5 sm:px-4">
                    <div className="flex min-w-0 items-center gap-2">
                        <span className="flex size-5 shrink-0 items-center justify-center rounded-[4px] bg-accent font-display text-[10px] font-bold leading-none text-white">
                            K
                        </span>
                        <span className="font-display text-[11px] font-semibold tracking-[-0.02em]">Klase</span>
                        <span aria-hidden="true" className="text-[11px] text-line-strong">
                            /
                        </span>
                        <span className="truncate text-[10.5px] text-muted">Gradebook</span>
                    </div>

                    <div className="flex shrink-0 items-center gap-3">
                        <span className="hidden items-center gap-1 font-mono text-[8.5px] uppercase tracking-[0.08em] text-muted sm:flex">
                            <CheckCircle2 className="size-3 text-accent" strokeWidth={2} />
                            Saved
                        </span>
                        <span className="hidden font-mono text-[8.5px] uppercase tracking-[0.08em] text-muted md:inline">
                            S.Y. 2025–2026
                        </span>
                        <span className="hidden text-[10px] text-muted sm:inline">R. Torres</span>
                        <span className="flex size-6 items-center justify-center rounded-full bg-accent-soft font-mono text-[8.5px] font-medium text-accent">
                            RT
                        </span>
                    </div>
                </div>

                <div className="flex">
                    <aside className="hidden w-[178px] shrink-0 flex-col border-r border-line bg-[#FBFBF8] px-2.5 py-3.5 lg:flex">
                        <p className="px-2 pb-2 font-mono text-[8.5px] uppercase tracking-[0.14em] text-muted">
                            Workspace
                        </p>
                        <ul className="space-y-0.5">
                            {sidebar.map((item) => (
                                <li key={item.label}>
                                    <div
                                        className={`flex items-center gap-2.5 rounded-[5px] border px-2 py-[7px] text-[11px] ${
                                            item.active
                                                ? 'border-line bg-white font-medium text-ink shadow-[0_1px_1px_rgba(32,37,31,0.03)]'
                                                : 'border-transparent text-muted'
                                        }`}
                                    >
                                        <item.icon className="size-3.5" strokeWidth={1.75} />
                                        <span className="flex-1">{item.label}</span>
                                        {item.badge ? (
                                            <span className="rounded-[3px] bg-warn-soft px-1 font-mono text-[8px] leading-[1.4] text-warn">
                                                {item.badge}
                                            </span>
                                        ) : null}
                                    </div>
                                </li>
                            ))}
                        </ul>

                        <div className="mt-auto rounded-[6px] border border-line bg-white p-2.5">
                            <div className="flex items-center justify-between">
                                <span className="font-mono text-[8.5px] uppercase tracking-[0.1em] text-muted">
                                    Q2 encoding
                                </span>
                                <span className="font-mono text-[9px] text-accent">68%</span>
                            </div>
                            <div className="mt-2 h-1 overflow-hidden rounded-full bg-[#EDEFE8]">
                                <div className="h-full w-[68%] rounded-full bg-accent" />
                            </div>
                            <p className="mt-2 flex items-center gap-1 text-[8.5px] text-muted">
                                <Clock className="size-2.5" strokeWidth={2} />
                                Closes Mar 21
                            </p>
                        </div>
                    </aside>

                    <div className="min-w-0 flex-1 p-3.5 sm:p-5">
                        <div className="flex flex-wrap items-start justify-between gap-3">
                            <div>
                                <p className="font-mono text-[8.5px] uppercase tracking-[0.14em] text-muted">
                                    S.Y. 2025–2026 · Second quarter
                                </p>
                                <p className="mt-1 font-display text-[16px] font-semibold tracking-[-0.025em] text-ink">
                                    Mathematics 9 — Grade 9 · Rizal
                                </p>
                            </div>
                            <div className="flex items-center gap-1.5">
                                <span className="hidden h-7 items-center rounded-[5px] border border-line bg-white px-2.5 text-[10px] text-ink-soft sm:flex">
                                    Export
                                </span>
                                <span className="flex h-7 items-center rounded-[5px] bg-accent px-2.5 text-[10px] font-medium text-white">
                                    Encode grades
                                </span>
                            </div>
                        </div>

                        <div className="mt-4 grid grid-cols-2 gap-2.5 lg:grid-cols-4">
                            {summary.map((stat) => (
                                <div key={stat.label} className="rounded-[7px] border border-line bg-white p-3">
                                    <div className="flex items-start justify-between gap-2">
                                        <p className="text-[8.5px] font-semibold uppercase tracking-[0.1em] text-muted">
                                            {stat.label}
                                        </p>
                                        <stat.icon className="size-3.5 text-muted/70" strokeWidth={1.75} />
                                    </div>
                                    <p className="mt-2 font-mono text-[20px] font-medium leading-none tracking-[-0.02em] text-ink">
                                        {stat.value}
                                    </p>
                                    <p className={`mt-1.5 text-[9px] leading-none ${metaTone[stat.tone ?? 'muted']}`}>
                                        {stat.meta}
                                    </p>
                                </div>
                            ))}
                        </div>

                        <div className="mt-4 overflow-hidden rounded-[7px] border border-line">
                            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line bg-[#FCFCFA] px-3.5 py-2.5 sm:px-4">
                                <div className="flex items-baseline gap-2">
                                    <p className="font-display text-[12px] font-semibold tracking-[-0.01em] text-ink">
                                        Class record
                                    </p>
                                    <span className="hidden font-mono text-[8.5px] uppercase tracking-[0.08em] text-muted sm:inline">
                                        Mathematics 9
                                    </span>
                                </div>
                                <div className="flex items-center gap-0.5 rounded-[5px] border border-line bg-white p-0.5">
                                    {['Q1', 'Q2', 'Q3', 'Q4'].map((quarter) => (
                                        <span
                                            key={quarter}
                                            className={`rounded-[3px] px-1.5 py-0.5 font-mono text-[9px] ${
                                                quarter === 'Q2'
                                                    ? 'bg-accent-soft font-medium text-accent'
                                                    : 'text-muted'
                                            }`}
                                        >
                                            {quarter}
                                        </span>
                                    ))}
                                </div>
                            </div>

                            <table className="w-full border-collapse">
                                <caption className="sr-only">
                                    Second quarter gradebook for Mathematics 9, Grade 9 Rizal
                                </caption>
                                <thead>
                                    <tr className="border-b border-line text-left">
                                        <th
                                            scope="col"
                                            className="px-3.5 py-2.5 text-[8.5px] font-semibold uppercase tracking-[0.1em] text-muted sm:px-4"
                                        >
                                            Student
                                        </th>
                                        <th
                                            scope="col"
                                            className="hidden px-2 py-2.5 text-right text-[8.5px] font-semibold uppercase tracking-[0.1em] text-muted sm:table-cell"
                                        >
                                            Written works
                                            <span className="mt-0.5 block font-mono text-[8px] font-normal tracking-normal text-muted">
                                                30%
                                            </span>
                                        </th>
                                        <th
                                            scope="col"
                                            className="hidden px-2 py-2.5 text-right text-[8.5px] font-semibold uppercase tracking-[0.1em] text-muted sm:table-cell"
                                        >
                                            Performance tasks
                                            <span className="mt-0.5 block font-mono text-[8px] font-normal tracking-normal text-muted">
                                                50%
                                            </span>
                                        </th>
                                        <th
                                            scope="col"
                                            className="hidden px-2 py-2.5 text-right text-[8.5px] font-semibold uppercase tracking-[0.1em] text-muted sm:table-cell"
                                        >
                                            Quarterly exam
                                            <span className="mt-0.5 block font-mono text-[8px] font-normal tracking-normal text-muted">
                                                20%
                                            </span>
                                        </th>
                                        <th
                                            scope="col"
                                            className="px-3.5 py-2.5 text-right text-[8.5px] font-semibold uppercase tracking-[0.1em] text-muted sm:px-4"
                                        >
                                            Final grade
                                        </th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-[#EEF0EA]">
                                    {students.map((student) => (
                                        <tr
                                            key={student.name}
                                            className="transition-colors duration-150 hover:bg-[#FAFAF7]"
                                        >
                                            <td className="px-3.5 py-2.5 sm:px-4">
                                                <div className="flex items-center gap-2.5">
                                                    <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-[#F1F2EC] font-mono text-[8.5px] font-medium text-ink-soft">
                                                        {student.initials}
                                                    </span>
                                                    <div className="min-w-0">
                                                        <p className="truncate text-[12px] font-medium leading-tight text-ink">
                                                            {student.name}
                                                        </p>
                                                        {student.note ? (
                                                            <p className="mt-0.5 font-mono text-[8px] uppercase tracking-[0.06em] text-warn">
                                                                {student.note}
                                                            </p>
                                                        ) : null}
                                                    </div>
                                                </div>
                                            </td>
                                            <td className="hidden px-2 py-2.5 text-right font-mono text-[11.5px] text-ink-soft sm:table-cell">
                                                {student.written}
                                            </td>
                                            <td className="hidden px-2 py-2.5 text-right font-mono text-[11.5px] text-ink-soft sm:table-cell">
                                                {student.performance}
                                            </td>
                                            <td className="hidden px-2 py-2.5 text-right font-mono text-[11.5px] text-ink-soft sm:table-cell">
                                                {student.exam}
                                            </td>
                                            <td className="px-3.5 py-2.5 text-right sm:px-4">
                                                <p className="font-mono text-[12.5px] font-medium leading-none text-ink">
                                                    {student.final}
                                                </p>
                                                <p
                                                    className={`mt-1 flex items-center justify-end gap-1 text-[8.5px] leading-none ${
                                                        student.final >= 90 ? 'text-accent' : 'text-muted'
                                                    }`}
                                                >
                                                    <span
                                                        aria-hidden="true"
                                                        className={`size-1 rounded-full ${
                                                            student.final >= 90 ? 'bg-accent' : 'bg-line-strong'
                                                        }`}
                                                    />
                                                    {student.descriptor}
                                                </p>
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>

                            <div className="flex flex-wrap items-center justify-between gap-2 border-t border-line bg-[#FCFCFA] px-3.5 py-2.5 font-mono text-[8px] uppercase tracking-[0.08em] text-muted sm:px-4">
                                <span>WW 30% · PT 50% · QE 20%</span>
                                <span className="text-accent">View all 42 students →</span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <figcaption className="mt-3 flex items-center justify-between gap-4 font-mono text-[9px] uppercase tracking-[0.12em] text-muted">
                <span>Gradebook · Second quarter · Grade 9 – Rizal</span>
                <span className="hidden sm:inline">Sample data</span>
            </figcaption>
        </figure>
    );
}

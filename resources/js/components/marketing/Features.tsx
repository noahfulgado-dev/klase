import { Calculator, Check, ChevronDown, FileText, Search, Trophy, Users } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Container } from './Container';
import { SectionHeading } from './SectionHeading';

function FeatureCard({ className = '', children }: { className?: string; children: ReactNode }) {
    return (
        <article
            className={`flex h-full flex-col rounded-[10px] border border-line bg-white p-5 transition-colors duration-200 hover:border-line-strong sm:p-6 ${className}`}
        >
            {children}
        </article>
    );
}

function FeatureHeader({ icon: Icon, title, description }: { icon: LucideIcon; title: string; description: string }) {
    return (
        <>
            <div className="flex items-center gap-2.5">
                <span className="flex size-8 shrink-0 items-center justify-center rounded-[6px] bg-accent-soft text-accent">
                    <Icon className="size-4" strokeWidth={1.75} />
                </span>
                <h3 className="font-display text-[16px] font-semibold tracking-[-0.02em] text-ink">{title}</h3>
            </div>
            <p className="mt-3 text-[13.5px] leading-[1.6] text-muted">{description}</p>
        </>
    );
}

function BulletList({ items }: { items: string[] }) {
    return (
        <ul className="mt-5 space-y-2 border-t border-line pt-4">
            {items.map((item) => (
                <li key={item} className="flex gap-2 text-[12.5px] leading-[1.55] text-ink-soft">
                    <Check className="mt-[3px] size-3 shrink-0 text-accent" strokeWidth={2.5} />
                    <span>{item}</span>
                </li>
            ))}
        </ul>
    );
}

export function Features() {
    return (
        <section id="features" className="scroll-mt-20 border-b border-line">
            <Container className="py-20 sm:py-24 lg:py-28">
                <SectionHeading
                    label="01 — Features"
                    title="Everything you need to keep your classes organized."
                    description="Four connected tools that replace the spreadsheet, the calculator, and the folder of printed forms."
                />

                <div className="mt-10 grid gap-3 md:grid-cols-2 lg:grid-cols-12">
                    <FeatureCard className="lg:col-span-7">
                        <div className="flex-1 lg:grid lg:grid-cols-[0.95fr_1.05fr] lg:gap-6">
                            <div className="flex flex-col">
                                <FeatureHeader
                                    icon={Users}
                                    title="Class masterlist"
                                    description="Keep student information organized in one place."
                                />
                                <BulletList
                                    items={[
                                        'Add, edit, and archive student records.',
                                        'Organize students by grade level and section.',
                                        'Search and filter student information.',
                                        'Import and export student lists.',
                                    ]}
                                />
                            </div>
                            <div className="mt-5 lg:mt-0 lg:flex lg:flex-col lg:justify-center">
                                <MasterlistPreview />
                            </div>
                        </div>
                    </FeatureCard>

                    <FeatureCard className="lg:col-span-5">
                        <FeatureHeader
                            icon={Calculator}
                            title="Grade management"
                            description="Make grade encoding and calculation easier."
                        />
                        <div className="mt-5">
                            <WeightsPreview />
                        </div>
                        <BulletList
                            items={[
                                'Encode grades per subject and grading period.',
                                'Organize written works, performance tasks, and exams.',
                                'Automatically calculate grades using configurable weights.',
                                'View individual student performance.',
                            ]}
                        />
                    </FeatureCard>

                    <FeatureCard className="lg:col-span-5">
                        <FeatureHeader
                            icon={FileText}
                            title="Report card generator"
                            description="Generate organized student report cards."
                        />
                        <div className="mt-5">
                            <ReportCardPreview />
                        </div>
                        <BulletList
                            items={[
                                'Automatically populate student information and grades.',
                                'Generate printable report cards.',
                                'Support PDF exports.',
                                'Organize report cards by grading period.',
                            ]}
                        />
                    </FeatureCard>

                    <FeatureCard className="lg:col-span-7">
                        <div className="flex-1 lg:grid lg:grid-cols-[0.95fr_1.05fr] lg:gap-6">
                            <div className="flex flex-col">
                                <FeatureHeader
                                    icon={Trophy}
                                    title="Student rankings"
                                    description="Understand class performance at a glance."
                                />
                                <BulletList
                                    items={[
                                        'Automatically rank students based on final grades.',
                                        'View rankings per section or subject.',
                                        'Display academic performance summaries.',
                                        'Highlight top-performing students.',
                                    ]}
                                />
                            </div>
                            <div className="mt-5 lg:mt-0 lg:flex lg:flex-col lg:justify-center">
                                <RankingsPreview />
                            </div>
                        </div>
                    </FeatureCard>
                </div>
            </Container>
        </section>
    );
}

const masterlist = [
    { initials: 'AC', name: 'Angela Cruz', section: '9 – Rizal' },
    { initials: 'JR', name: 'John Reyes', section: '9 – Rizal' },
    { initials: 'MD', name: 'Mark Dela Peña', section: '9 – Rizal' },
    { initials: 'MS', name: 'Maria Santos', section: '9 – Mabini' },
    { initials: 'SM', name: 'Sofia Mendoza', section: '9 – Mabini' },
];

function MasterlistPreview() {
    return (
        <div className="overflow-hidden rounded-[7px] border border-line bg-[#FBFBF8]">
            <div className="flex items-center justify-between gap-2 border-b border-line px-2.5 py-2">
                <span className="flex flex-1 items-center gap-1.5 rounded-[4px] border border-line bg-white px-2 py-1 text-[9.5px] text-muted">
                    <Search className="size-2.5" strokeWidth={2} />
                    Search students
                </span>
                <span className="flex items-center gap-1 font-mono text-[8px] uppercase tracking-[0.06em] text-muted">
                    Grade 9
                    <ChevronDown className="size-2.5" strokeWidth={2} />
                </span>
            </div>
            <ul className="divide-y divide-line/70">
                {masterlist.map((student) => (
                    <li key={student.name} className="flex items-center gap-2 px-2.5 py-2">
                        <span className="flex size-5 shrink-0 items-center justify-center rounded-full border border-line bg-white font-mono text-[7.5px] text-ink-soft">
                            {student.initials}
                        </span>
                        <span className="flex-1 truncate text-[10.5px] text-ink">{student.name}</span>
                        <span className="hidden font-mono text-[8px] uppercase tracking-[0.04em] text-muted sm:inline">
                            {student.section}
                        </span>
                        <span aria-hidden="true" className="size-1 shrink-0 rounded-full bg-accent" />
                    </li>
                ))}
            </ul>
            <div className="flex items-center justify-between border-t border-line px-2.5 py-2 font-mono text-[8px] uppercase tracking-[0.08em] text-muted">
                <span>84 students</span>
                <span className="text-accent">+ Import list</span>
            </div>
        </div>
    );
}

const weights = [
    { label: 'Written works', weight: 30 },
    { label: 'Performance tasks', weight: 50 },
    { label: 'Quarterly exam', weight: 20 },
];

function WeightsPreview() {
    return (
        <div className="rounded-[7px] border border-line bg-[#FBFBF8] p-3">
            <div className="flex items-center justify-between">
                <span className="text-[10.5px] font-medium text-ink">Mathematics 9</span>
                <span className="font-mono text-[8px] uppercase tracking-[0.08em] text-muted">Q2 weights</span>
            </div>
            <div className="mt-3 space-y-2.5">
                {weights.map((item) => (
                    <div key={item.label}>
                        <div className="flex items-center justify-between text-[9.5px] text-ink-soft">
                            <span>{item.label}</span>
                            <span className="font-mono text-[9px] text-muted">{item.weight}%</span>
                        </div>
                        <div className="mt-1 h-1 overflow-hidden rounded-full bg-[#EDEFE8]">
                            <div className="h-full rounded-full bg-accent" style={{ width: `${item.weight}%` }} />
                        </div>
                    </div>
                ))}
            </div>
            <div className="mt-3 flex items-end justify-between border-t border-line pt-2.5">
                <div>
                    <p className="font-mono text-[8px] uppercase tracking-[0.08em] text-muted">Maria Santos · Final</p>
                    <p className="mt-0.5 text-[8.5px] text-accent">Outstanding</p>
                </div>
                <p className="font-mono text-[19px] font-medium leading-none text-ink">92</p>
            </div>
        </div>
    );
}

const reportSubjects = [
    { subject: 'Mathematics', grade: 92 },
    { subject: 'Science', grade: 94 },
    { subject: 'English', grade: 90 },
];

function ReportCardPreview() {
    return (
        <div className="rounded-[4px] border border-line bg-white p-3 shadow-[0_10px_24px_-20px_rgba(32,37,31,0.45)]">
            <div className="flex items-start justify-between gap-2 border-b border-line pb-2">
                <div>
                    <p className="font-mono text-[7.5px] uppercase tracking-[0.12em] text-muted">Student report card</p>
                    <p className="mt-1 font-display text-[11px] font-semibold text-ink">Maria Santos</p>
                    <p className="text-[8px] text-muted">Grade 9 · Rizal · Second quarter</p>
                </div>
                <FileText className="size-3.5 shrink-0 text-accent" strokeWidth={1.75} />
            </div>
            <dl className="mt-2 space-y-1.5">
                {reportSubjects.map((row) => (
                    <div key={row.subject} className="flex items-center justify-between text-[9.5px]">
                        <dt className="text-ink-soft">{row.subject}</dt>
                        <dd className="font-mono text-[9.5px] text-ink">{row.grade}</dd>
                    </div>
                ))}
            </dl>
            <div className="mt-2.5 flex items-center justify-between border-t border-line pt-2">
                <span className="font-mono text-[7.5px] uppercase tracking-[0.1em] text-muted">General average</span>
                <span className="font-mono text-[11px] font-medium text-ink">92.0</span>
            </div>
        </div>
    );
}

const ranking = [
    { name: 'Angela Cruz', grade: 95, width: '95%' },
    { name: 'Maria Santos', grade: 92, width: '92%' },
    { name: 'Mark Dela Peña', grade: 88, width: '88%' },
    { name: 'John Reyes', grade: 87, width: '87%' },
    { name: 'Sofia Mendoza', grade: 84, width: '84%' },
    { name: 'Liam Castillo', grade: 82, width: '82%' },
    { name: 'Isabella Ramos', grade: 81, width: '81%' },
];

function RankingsPreview() {
    return (
        <div className="rounded-[7px] border border-line bg-[#FBFBF8] p-3">
            <div className="flex items-center justify-between">
                <span className="font-mono text-[8px] uppercase tracking-[0.1em] text-muted">
                    Top performers · Grade 9
                </span>
                <Trophy className="size-3 text-accent" strokeWidth={2} />
            </div>
            <ul className="mt-2.5 space-y-2">
                {ranking.map((student, index) => (
                    <li key={student.name} className="grid grid-cols-[16px_1fr_auto] items-center gap-2">
                        <span className="font-mono text-[8.5px] text-muted">{String(index + 1).padStart(2, '0')}</span>
                        <div className="min-w-0">
                            <p className="truncate text-[10.5px] text-ink">{student.name}</p>
                            <div className="mt-1 h-[3px] overflow-hidden rounded-full bg-[#E8EBE3]">
                                <div className="h-full rounded-full bg-accent" style={{ width: student.width }} />
                            </div>
                        </div>
                        <span className="font-mono text-[11px] font-medium text-ink">{student.grade}</span>
                    </li>
                ))}
            </ul>
            <p className="mt-2.5 border-t border-line pt-2 font-mono text-[8px] uppercase tracking-[0.08em] text-muted">
                Ranked by final grade · 7 of 42 students
            </p>
        </div>
    );
}

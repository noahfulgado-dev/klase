import { Head } from '@inertiajs/react';
import { BookOpen, CheckCircle2, Plus } from 'lucide-react';
import { useState } from 'react';

import { AddClassDialog } from '../components/dashboard/AddClassDialog';
import { ClassroomPicker } from '../components/dashboard/ClassroomPicker';
import { GradebookTable } from '../components/dashboard/GradebookTable';
import { StatCards } from '../components/dashboard/StatCards';
import type {
    ClassroomSummary,
    DashboardStats,
    Encoding,
    GradeRow,
    GradingSystem,
} from '../components/dashboard/types';
import { WorkspaceShell } from '../components/dashboard/WorkspaceShell';
import { firstName, quarterName } from '../lib/format';
import type { AuthUser } from '../types';

interface DashboardProps {
    auth: { user: AuthUser };
    status: string | null;
    stats: DashboardStats;
    classrooms: ClassroomSummary[];
    selectedClass: ClassroomSummary | null;
    quarter: number;
    gradingSystem: GradingSystem;
    gradebook: GradeRow[];
    encoding: Encoding;
}

function EmptyState({ onAddClass }: { onAddClass: () => void }) {
    return (
        <section className="rounded-[10px] border border-dashed border-line-strong bg-white px-6 py-14 text-center">
            <span className="mx-auto flex size-11 items-center justify-center rounded-full bg-accent-soft text-accent">
                <BookOpen className="size-5" strokeWidth={1.75} />
            </span>
            <h2 className="mt-4 font-display text-[20px] font-semibold tracking-[-0.025em] text-ink">No classes yet</h2>
            <p className="mx-auto mt-2 max-w-[46ch] text-[13.5px] leading-[1.7] text-muted">
                Add your first class to start building its student masterlist and gradebook. Class averages and pending
                grades will show up here.
            </p>
            <button
                type="button"
                onClick={onAddClass}
                className="mt-5 inline-flex h-9 items-center justify-center gap-1.5 rounded-[6px] bg-accent px-4 text-[12.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c]"
            >
                <Plus className="size-4" strokeWidth={2} />
                Add your first class
            </button>
        </section>
    );
}

export default function Dashboard({
    auth,
    status,
    stats,
    classrooms,
    selectedClass,
    quarter,
    gradingSystem,
    gradebook,
    encoding,
}: DashboardProps) {
    const user = auth.user;
    const schoolYear = selectedClass?.schoolYear ?? classrooms[0]?.schoolYear ?? '2025–2026';

    const [classDialogOpen, setClassDialogOpen] = useState(false);

    return (
        <>
            <Head title="Dashboard - Klase" />

            <WorkspaceShell user={user} encoding={encoding} hasClasses={classrooms.length > 0}>
                <div className="space-y-8 lg:space-y-10">
                    <header className="flex flex-wrap items-end justify-between gap-4">
                        <div>
                            <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-accent">
                                Overview · S.Y. {schoolYear}
                            </p>
                            <h1 className="mt-2 font-display text-[28px] font-semibold leading-[1.1] tracking-[-0.035em] text-ink sm:text-[34px]">
                                Welcome back, {firstName(user.name)}!
                            </h1>
                            <p className="mt-2 max-w-[54ch] text-[14px] leading-[1.65] text-muted">
                                {classrooms.length === 0
                                    ? 'Your workspace is ready. Class averages, pending grades, and every gradebook will show up here.'
                                    : `Here's how your classes are shaping up for the ${quarterName(quarter).toLowerCase()} quarter.`}
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => setClassDialogOpen(true)}
                            className="inline-flex h-9 shrink-0 items-center justify-center gap-1.5 rounded-[6px] bg-accent px-4 text-[12.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c]"
                        >
                            <Plus className="size-4" strokeWidth={2} />
                            Add class
                        </button>
                    </header>

                    {status ? (
                        <div
                            role="status"
                            className="flex items-start gap-2.5 rounded-[8px] border border-[#cdddcb] bg-accent-soft px-4 py-3 text-[13px] leading-relaxed text-accent-deep"
                        >
                            <CheckCircle2 className="mt-0.5 size-4 shrink-0 text-accent" strokeWidth={2} />
                            {status}
                        </div>
                    ) : null}

                    <StatCards stats={stats} quarter={quarter} schoolYear={`S.Y. ${schoolYear}`} />

                    {classrooms.length === 0 || selectedClass === null ? (
                        <EmptyState onAddClass={() => setClassDialogOpen(true)} />
                    ) : (
                        <>
                            <ClassroomPicker
                                classrooms={classrooms}
                                selectedId={selectedClass.id}
                                quarter={quarter}
                                onAddClass={() => setClassDialogOpen(true)}
                            />
                            <GradebookTable
                                classroom={selectedClass}
                                gradebook={gradebook}
                                quarter={quarter}
                                gradingSystem={gradingSystem}
                            />
                        </>
                    )}
                </div>
            </WorkspaceShell>

            <AddClassDialog open={classDialogOpen} onClose={() => setClassDialogOpen(false)} />
        </>
    );
}

import { Link } from '@inertiajs/react';
import { FileText, Pencil, Plus, SlidersHorizontal } from 'lucide-react';
import { useState } from 'react';

import { initials, quarterName } from '../../lib/format';
import { AddStudentDialog } from './AddStudentDialog';
import { GradeDialog } from './GradeDialog';
import { GradingSystemDialog } from './GradingSystemDialog';
import type { ClassroomSummary, GradeRow, GradingSystem } from './types';

const QUARTERS = [1, 2, 3, 4];

const scoreHeader = 'px-3 py-3 text-right text-[9.5px] font-semibold uppercase tracking-[0.1em] text-muted';

function ScoreCell({ value }: { value: number | null }) {
    return (
        <td className="px-3 py-3 text-right font-mono text-[12.5px] text-ink-soft">
            {value !== null ? (
                value
            ) : (
                <>
                    <span aria-hidden="true" className="text-muted">
                        —
                    </span>
                    <span className="sr-only">Not yet encoded</span>
                </>
            )}
        </td>
    );
}

interface GradebookTableProps {
    classroom: ClassroomSummary;
    gradebook: GradeRow[];
    quarter: number;
    gradingSystem: GradingSystem;
}

export function GradebookTable({ classroom, gradebook, quarter, gradingSystem }: GradebookTableProps) {
    const total = gradebook.length;
    const pending = classroom.pending;
    const [studentDialogOpen, setStudentDialogOpen] = useState(false);
    const [gradingSystemDialogOpen, setGradingSystemDialogOpen] = useState(false);
    const [editingStudent, setEditingStudent] = useState<GradeRow | null>(null);

    return (
        <>
            <section id="gradebook" className="scroll-mt-20">
                <div className="overflow-hidden rounded-[10px] border border-line-strong bg-white shadow-[0_1px_2px_rgba(32,37,31,0.04)]">
                    <div className="flex flex-wrap items-start justify-between gap-4 border-b border-line bg-[#FCFCFA] px-4 py-4 sm:px-6 sm:py-5">
                        <div className="min-w-0">
                            <p className="font-mono text-[9.5px] uppercase tracking-[0.14em] text-muted">
                                Class record · S.Y. {classroom.schoolYear}
                            </p>
                            <h2 className="mt-1 font-display text-[18px] font-semibold tracking-[-0.025em] text-ink sm:text-[21px]">
                                {classroom.name} — {classroom.section}
                            </h2>
                            <p className="mt-1 text-[12.5px] text-muted">
                                {total} {total === 1 ? 'student' : 'students'} ·{' '}
                                {pending === 0
                                    ? `All Q${quarter} grades encoded`
                                    : `${pending} awaiting Q${quarter} grades`}
                                <span className="sm:hidden"> · Swipe to see all scores</span>
                            </p>
                        </div>

                        <div className="flex flex-wrap items-center gap-2.5">
                            <button
                                type="button"
                                onClick={() => setGradingSystemDialogOpen(true)}
                                className="inline-flex h-8 items-center justify-center gap-1.5 rounded-[6px] border border-line-strong bg-white px-3 text-[12px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent"
                            >
                                <SlidersHorizontal className="size-3.5" strokeWidth={1.75} />
                                Grading system
                            </button>
                            <button
                                type="button"
                                onClick={() => setStudentDialogOpen(true)}
                                className="inline-flex h-8 items-center justify-center gap-1.5 rounded-[6px] border border-line-strong bg-white px-3 text-[12px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent"
                            >
                                <Plus className="size-3.5" strokeWidth={2} />
                                Add student
                            </button>
                            <a
                                href={`/classes/${classroom.id}/gradebook/export?quarter=${quarter}`}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="inline-flex h-8 items-center justify-center gap-1.5 rounded-[6px] border border-line-strong bg-white px-3 text-[12px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent"
                            >
                                <FileText className="size-3.5" strokeWidth={1.75} />
                                Preview PDF
                            </a>
                            <nav
                                aria-label="Quarter"
                                className="flex items-center gap-0.5 rounded-[6px] border border-line bg-white p-0.5"
                            >
                                {QUARTERS.map((item) => {
                                    const active = item === quarter;

                                    return (
                                        <Link
                                            key={item}
                                            href={`/dashboard?class=${classroom.id}&quarter=${item}`}
                                            preserveScroll
                                            aria-current={active ? 'true' : undefined}
                                            className={`rounded-[4px] px-2.5 py-1.5 font-mono text-[11px] transition-colors duration-150 ${
                                                active
                                                    ? 'bg-accent-soft font-medium text-accent'
                                                    : 'text-muted hover:text-ink'
                                            }`}
                                        >
                                            Q{item}
                                        </Link>
                                    );
                                })}
                            </nav>
                        </div>
                    </div>

                    <div className="overflow-x-auto [contain:paint]">
                        <table className="w-full min-w-[640px] border-collapse">
                            <caption className="sr-only">
                                {quarterName(quarter)} quarter gradebook for {classroom.name}, {classroom.section}
                            </caption>
                            <thead>
                                <tr className="border-b border-line text-left">
                                    <th
                                        scope="col"
                                        className="px-4 py-3 text-[9.5px] font-semibold uppercase tracking-[0.1em] text-muted sm:px-6"
                                    >
                                        Student
                                    </th>
                                    <th scope="col" className={scoreHeader}>
                                        Written works
                                        <span className="mt-0.5 block font-mono text-[9px] font-normal tracking-normal text-muted">
                                            {gradingSystem.writtenWork}%
                                        </span>
                                    </th>
                                    <th scope="col" className={scoreHeader}>
                                        Performance tasks
                                        <span className="mt-0.5 block font-mono text-[9px] font-normal tracking-normal text-muted">
                                            {gradingSystem.performanceTask}%
                                        </span>
                                    </th>
                                    <th scope="col" className={scoreHeader}>
                                        Quarterly exam
                                        <span className="mt-0.5 block font-mono text-[9px] font-normal tracking-normal text-muted">
                                            {gradingSystem.quarterlyExam}%
                                        </span>
                                    </th>
                                    <th
                                        scope="col"
                                        className="px-4 py-3 text-right text-[9.5px] font-semibold uppercase tracking-[0.1em] text-muted sm:px-6"
                                    >
                                        Final grade
                                    </th>
                                    <th scope="col" className="px-4 py-3 text-right sm:px-6">
                                        <span className="sr-only">Scores</span>
                                    </th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#EEF0EA]">
                                {gradebook.length === 0 ? (
                                    <tr>
                                        <td colSpan={6} className="px-6 py-10 text-center text-[13px] text-muted">
                                            No students in this class yet.
                                        </td>
                                    </tr>
                                ) : (
                                    gradebook.map((student) => (
                                        <tr
                                            key={student.id}
                                            className="transition-colors duration-150 hover:bg-[#FAFAF7]"
                                        >
                                            <td className="px-4 py-3 sm:px-6">
                                                <div className="flex items-center gap-3">
                                                    <span className="flex size-7 shrink-0 items-center justify-center rounded-full bg-[#F1F2EC] font-mono text-[9.5px] font-medium text-ink-soft">
                                                        {initials(student.name)}
                                                    </span>
                                                    <div className="min-w-0">
                                                        <p className="truncate text-[13px] font-medium leading-tight text-ink">
                                                            {student.name}
                                                        </p>
                                                        {student.missing > 0 ? (
                                                            <p className="mt-1 font-mono text-[9px] uppercase tracking-[0.06em] text-warn">
                                                                {student.missing === 3
                                                                    ? 'Not yet encoded'
                                                                    : `${student.missing} ${student.missing === 1 ? 'grade' : 'grades'} missing`}
                                                            </p>
                                                        ) : null}
                                                    </div>
                                                </div>
                                            </td>
                                            <ScoreCell value={student.writtenWork} />
                                            <ScoreCell value={student.performanceTask} />
                                            <ScoreCell value={student.quarterlyExam} />
                                            <td className="px-4 py-3 text-right sm:px-6">
                                                {student.finalGrade !== null ? (
                                                    <>
                                                        <p className="font-mono text-[13px] font-medium leading-none text-ink">
                                                            {student.finalGrade}
                                                        </p>
                                                        <p
                                                            className={`mt-1.5 flex items-center justify-end gap-1.5 text-[10px] leading-none ${
                                                                student.finalGrade >= 90 ? 'text-accent' : 'text-muted'
                                                            }`}
                                                        >
                                                            <span
                                                                aria-hidden="true"
                                                                className={`size-1 rounded-full ${
                                                                    student.finalGrade >= 90
                                                                        ? 'bg-accent'
                                                                        : 'bg-line-strong'
                                                                }`}
                                                            />
                                                            {student.descriptor}
                                                        </p>
                                                    </>
                                                ) : (
                                                    <>
                                                        <p className="font-mono text-[13px] font-medium leading-none text-muted">
                                                            —
                                                        </p>
                                                        <p className="mt-1.5 flex items-center justify-end gap-1.5 text-[10px] leading-none text-warn">
                                                            <span
                                                                aria-hidden="true"
                                                                className="size-1 rounded-full bg-warn/60"
                                                            />
                                                            Pending
                                                        </p>
                                                    </>
                                                )}
                                            </td>
                                            <td className="px-4 py-3 text-right sm:px-6">
                                                <button
                                                    type="button"
                                                    onClick={() => setEditingStudent(student)}
                                                    className="inline-flex h-8 items-center justify-center gap-1.5 rounded-[6px] border border-line-strong bg-white px-2.5 text-[11.5px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent"
                                                >
                                                    <Pencil className="size-3.5" strokeWidth={1.75} />
                                                    {student.missing === 3 ? 'Encode' : 'Edit'}
                                                </button>
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>

                    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 border-t border-line bg-[#FCFCFA] px-4 py-3 font-mono text-[9.5px] uppercase tracking-[0.08em] text-muted sm:px-6">
                        <span>
                            WW {gradingSystem.writtenWork}% · PT {gradingSystem.performanceTask}% · QE{' '}
                            {gradingSystem.quarterlyExam}%
                        </span>
                        <span className="flex items-center gap-4">
                            <span>
                                Class average{' '}
                                <span className="text-ink-soft">
                                    {classroom.average !== null ? classroom.average.toFixed(1) : '—'}
                                </span>
                            </span>
                            <span className={pending === 0 ? 'text-accent' : 'text-warn'}>
                                {pending === 0 ? 'Complete' : `${pending} pending`}
                            </span>
                        </span>
                    </div>
                </div>
            </section>

            <AddStudentDialog
                open={studentDialogOpen}
                classroomId={classroom.id}
                classroomName={`${classroom.name} - ${classroom.section}`}
                onClose={() => setStudentDialogOpen(false)}
            />

            {editingStudent !== null ? (
                <GradeDialog
                    classroomId={classroom.id}
                    student={editingStudent}
                    quarter={quarter}
                    gradingSystem={gradingSystem}
                    onClose={() => setEditingStudent(null)}
                />
            ) : null}

            {gradingSystemDialogOpen ? (
                <GradingSystemDialog
                    classroomId={classroom.id}
                    classroomName={`${classroom.name} - ${classroom.section}`}
                    gradingSystem={gradingSystem}
                    onClose={() => setGradingSystemDialogOpen(false)}
                />
            ) : null}
        </>
    );
}

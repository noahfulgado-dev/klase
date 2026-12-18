import { Link } from '@inertiajs/react';
import { ArrowUpRight, CheckCircle2, Plus } from 'lucide-react';

import type { ClassroomSummary } from './types';

interface ClassroomPickerProps {
    classrooms: ClassroomSummary[];
    selectedId: number;
    quarter: number;
    onAddClass: () => void;
}

export function ClassroomPicker({ classrooms, selectedId, quarter, onAddClass }: ClassroomPickerProps) {
    return (
        <section id="classes" className="scroll-mt-20">
            <div className="flex flex-wrap items-end justify-between gap-2">
                <div>
                    <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-accent">Classes</p>
                    <h2 className="mt-1.5 font-display text-[22px] font-semibold tracking-[-0.03em] text-ink sm:text-[25px]">
                        Your classes
                    </h2>
                </div>
                <div className="flex flex-wrap items-center gap-3">
                    <p className="text-[12.5px] text-muted">Select a class to open its gradebook below.</p>
                    <button
                        type="button"
                        onClick={onAddClass}
                        className="inline-flex h-8 items-center justify-center gap-1.5 rounded-[6px] border border-line-strong bg-white px-3 text-[12px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent"
                    >
                        <Plus className="size-3.5" strokeWidth={2} />
                        Add class
                    </button>
                </div>
            </div>

            <div className="mt-5 grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
                {classrooms.map((classroom) => {
                    const selected = classroom.id === selectedId;

                    return (
                        <Link
                            key={classroom.id}
                            href={`/dashboard?class=${classroom.id}&quarter=${quarter}`}
                            preserveScroll
                            aria-current={selected ? 'true' : undefined}
                            className={`group rounded-[10px] border p-4 transition-colors duration-150 ${
                                selected
                                    ? 'border-accent bg-[#F3F6F2] shadow-[0_1px_2px_rgba(32,37,31,0.04)]'
                                    : 'border-line bg-white hover:border-line-strong hover:bg-[#FCFCFA]'
                            }`}
                        >
                            <div className="flex items-start justify-between gap-3">
                                <div className="min-w-0">
                                    <p className="font-display text-[15px] font-semibold tracking-[-0.02em] text-ink">
                                        {classroom.name}
                                    </p>
                                    <p className="mt-0.5 text-[12px] text-muted">{classroom.section}</p>
                                </div>
                                {selected ? (
                                    <CheckCircle2 className="size-4 shrink-0 text-accent" strokeWidth={2} />
                                ) : (
                                    <ArrowUpRight
                                        className="size-4 shrink-0 text-muted/60 transition-colors duration-150 group-hover:text-ink"
                                        strokeWidth={1.75}
                                    />
                                )}
                            </div>

                            <div className="mt-4 flex items-center gap-x-4 border-t border-line/80 pt-3 font-mono text-[10px] uppercase tracking-[0.06em]">
                                <span>
                                    <span className="text-ink-soft">{classroom.studentsCount}</span>{' '}
                                    <span className="text-muted">students</span>
                                </span>
                                <span>
                                    <span className={classroom.average !== null ? 'text-ink-soft' : 'text-muted'}>
                                        {classroom.average !== null ? classroom.average.toFixed(1) : '—'}
                                    </span>{' '}
                                    <span className="text-muted">avg</span>
                                </span>
                                <span className="ml-auto">
                                    {classroom.pending === 0 ? (
                                        <span className="text-accent">Complete</span>
                                    ) : (
                                        <>
                                            <span className="text-warn">{classroom.pending}</span>{' '}
                                            <span className="text-warn">pending</span>
                                        </>
                                    )}
                                </span>
                            </div>
                        </Link>
                    );
                })}
            </div>
        </section>
    );
}

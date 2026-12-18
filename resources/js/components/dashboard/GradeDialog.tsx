import { useForm } from '@inertiajs/react';
import { X } from 'lucide-react';
import { useEffect, useId } from 'react';
import type { FormEvent } from 'react';

import { quarterName } from '../../lib/format';
import { TextField } from '../auth/TextField';
import type { GradeRow, GradingSystem } from './types';

interface GradeDialogProps {
    classroomId: number;
    student: GradeRow;
    quarter: number;
    gradingSystem: GradingSystem;
    onClose: () => void;
}

export function GradeDialog({ classroomId, student, quarter, gradingSystem, onClose }: GradeDialogProps) {
    const titleId = useId();
    const { data, setData, put, processing, errors, transform } = useForm({
        writtenWork: student.writtenWork !== null ? String(student.writtenWork) : '',
        performanceTask: student.performanceTask !== null ? String(student.performanceTask) : '',
        quarterlyExam: student.quarterlyExam !== null ? String(student.quarterlyExam) : '',
    });

    transform((data) => ({
        quarter,
        writtenWork: data.writtenWork === '' ? null : Number(data.writtenWork),
        performanceTask: data.performanceTask === '' ? null : Number(data.performanceTask),
        quarterlyExam: data.quarterlyExam === '' ? null : Number(data.quarterlyExam),
    }));

    useEffect(() => {
        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape' && !processing) onClose();
        }

        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    }, [processing, onClose]);

    function close() {
        if (processing) return;
        onClose();
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        put(`/classes/${classroomId}/students/${student.id}/grade`, {
            preserveScroll: true,
            onSuccess: () => onClose(),
        });
    }

    return (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
            <div aria-hidden="true" className="absolute inset-0 bg-ink/35 backdrop-blur-[1px]" onClick={close} />
            <div
                role="dialog"
                aria-modal="true"
                aria-labelledby={titleId}
                className="relative w-full max-w-lg rounded-[10px] border border-line-strong bg-white p-5 shadow-[0_20px_50px_rgba(32,37,31,0.18)] sm:p-6"
            >
                <div className="flex items-start justify-between gap-4">
                    <div>
                        <p className="font-mono text-[9.5px] uppercase tracking-[0.14em] text-muted">
                            {quarterName(quarter)} quarter scores
                        </p>
                        <h2
                            id={titleId}
                            className="mt-1 font-display text-[20px] font-semibold tracking-[-0.025em] text-ink"
                        >
                            {student.name}
                        </h2>
                        <p className="mt-1 text-[12.5px] leading-relaxed text-muted">
                            Enter scores out of 100. Leave a field blank if it isn't encoded yet.
                        </p>
                    </div>
                    <button
                        type="button"
                        onClick={close}
                        aria-label="Close dialog"
                        className="-mr-1 -mt-1 flex size-8 shrink-0 items-center justify-center rounded-[6px] text-muted transition-colors duration-150 hover:bg-paper hover:text-ink"
                    >
                        <X className="size-4" strokeWidth={1.75} />
                    </button>
                </div>

                <form onSubmit={submit} noValidate className="mt-5 space-y-4">
                    <div className="grid gap-3 sm:grid-cols-3">
                        <TextField
                            label="Written works"
                            name="writtenWork"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            max={100}
                            autoFocus
                            placeholder="0-100"
                            hint={`${gradingSystem.writtenWork}% of grade`}
                            value={data.writtenWork}
                            onChange={(event) => setData('writtenWork', event.target.value)}
                            error={errors.writtenWork}
                        />
                        <TextField
                            label="Performance"
                            name="performanceTask"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            max={100}
                            placeholder="0-100"
                            hint={`${gradingSystem.performanceTask}% of grade`}
                            value={data.performanceTask}
                            onChange={(event) => setData('performanceTask', event.target.value)}
                            error={errors.performanceTask}
                        />
                        <TextField
                            label="Quarterly exam"
                            name="quarterlyExam"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            max={100}
                            placeholder="0-100"
                            hint={`${gradingSystem.quarterlyExam}% of grade`}
                            value={data.quarterlyExam}
                            onChange={(event) => setData('quarterlyExam', event.target.value)}
                            error={errors.quarterlyExam}
                        />
                    </div>

                    <div className="flex items-center justify-end gap-2 pt-2">
                        <button
                            type="button"
                            onClick={close}
                            disabled={processing}
                            className="inline-flex h-9 items-center justify-center rounded-[6px] border border-line-strong bg-white px-3.5 text-[12.5px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent disabled:opacity-60"
                        >
                            Cancel
                        </button>
                        <button
                            type="submit"
                            disabled={processing}
                            className="inline-flex h-9 items-center justify-center rounded-[6px] bg-accent px-4 text-[12.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c] disabled:cursor-not-allowed disabled:opacity-70"
                        >
                            {processing ? 'Saving scores.' : 'Save scores'}
                        </button>
                    </div>
                </form>
            </div>
        </div>
    );
}

import { useForm } from '@inertiajs/react';
import { X } from 'lucide-react';
import { useEffect, useId } from 'react';
import type { FormEvent } from 'react';

import { TextField } from '../auth/TextField';
import type { GradingSystem } from './types';

interface GradingSystemDialogProps {
    classroomId: number;
    classroomName: string;
    gradingSystem: GradingSystem;
    onClose: () => void;
}

export function GradingSystemDialog({ classroomId, classroomName, gradingSystem, onClose }: GradingSystemDialogProps) {
    const titleId = useId();
    const { data, setData, put, processing, errors, transform } = useForm({
        writtenWork: String(gradingSystem.writtenWork),
        performanceTask: String(gradingSystem.performanceTask),
        quarterlyExam: String(gradingSystem.quarterlyExam),
    });

    transform((data) => ({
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

    const total =
        (Number(data.writtenWork) || 0) + (Number(data.performanceTask) || 0) + (Number(data.quarterlyExam) || 0);

    function close() {
        if (processing) return;
        onClose();
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        put(`/classes/${classroomId}/grading-system`, {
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
                className="relative w-full max-w-md rounded-[10px] border border-line-strong bg-white p-5 shadow-[0_20px_50px_rgba(32,37,31,0.18)] sm:p-6"
            >
                <div className="flex items-start justify-between gap-4">
                    <div>
                        <h2
                            id={titleId}
                            className="font-display text-[20px] font-semibold tracking-[-0.025em] text-ink"
                        >
                            Grading system
                        </h2>
                        <p className="mt-1 text-[12.5px] leading-relaxed text-muted">
                            Set how much each component contributes to final grades for {classroomName}.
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
                    <div className="grid grid-cols-3 gap-3">
                        <TextField
                            label="Written works"
                            name="writtenWork"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            max={100}
                            required
                            autoFocus
                            placeholder="30"
                            hint="Percent"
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
                            required
                            placeholder="50"
                            hint="Percent"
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
                            required
                            placeholder="20"
                            hint="Percent"
                            value={data.quarterlyExam}
                            onChange={(event) => setData('quarterlyExam', event.target.value)}
                            error={errors.quarterlyExam}
                        />
                    </div>

                    <p
                        className={`rounded-[6px] px-3 py-2 font-mono text-[11px] ${
                            total === 100 ? 'bg-accent-soft text-accent' : 'bg-warn-soft text-warn'
                        }`}
                    >
                        Total weight: {total}%{total === 100 ? '' : ' (must equal 100%)'}
                    </p>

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
                            {processing ? 'Saving.' : 'Save grading system'}
                        </button>
                    </div>
                </form>
            </div>
        </div>
    );
}

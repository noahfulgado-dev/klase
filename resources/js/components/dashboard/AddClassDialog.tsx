import { useForm } from '@inertiajs/react';
import { X } from 'lucide-react';
import { useEffect, useId } from 'react';
import type { FormEvent } from 'react';

import { TextField } from '../auth/TextField';

interface AddClassDialogProps {
    open: boolean;
    onClose: () => void;
}

export function AddClassDialog({ open, onClose }: AddClassDialogProps) {
    const titleId = useId();
    const { data, setData, post, processing, errors, reset, clearErrors } = useForm({
        name: '',
        section: '',
        schoolYear: '2025-2026',
    });

    useEffect(() => {
        if (!open) return;

        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape' && !processing) onClose();
        }

        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    }, [open, processing, onClose]);

    if (!open) return null;

    function close() {
        if (processing) return;
        reset();
        clearErrors();
        onClose();
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        post('/classes', {
            preserveScroll: true,
            onSuccess: () => {
                reset();
                onClose();
            },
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
                            Add a class
                        </h2>
                        <p className="mt-1 text-[12.5px] leading-relaxed text-muted">
                            Set up a class to start building its masterlist and gradebook.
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
                    <TextField
                        label="Class name"
                        name="name"
                        type="text"
                        required
                        autoFocus
                        placeholder="Mathematics 9"
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        error={errors.name}
                    />
                    <TextField
                        label="Section"
                        name="section"
                        type="text"
                        required
                        placeholder="Grade 9 - Rizal"
                        value={data.section}
                        onChange={(event) => setData('section', event.target.value)}
                        error={errors.section}
                    />
                    <TextField
                        label="School year"
                        name="schoolYear"
                        type="text"
                        required
                        placeholder="2025-2026"
                        value={data.schoolYear}
                        onChange={(event) => setData('schoolYear', event.target.value)}
                        error={errors.schoolYear}
                    />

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
                            {processing ? 'Adding class.' : 'Add class'}
                        </button>
                    </div>
                </form>
            </div>
        </div>
    );
}

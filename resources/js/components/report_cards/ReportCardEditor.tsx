import type { InertiaForm } from '@inertiajs/react';
import { Plus, RotateCcw, Trash2 } from 'lucide-react';
import { Fragment, useId, useState } from 'react';
import type { ReactNode } from 'react';

import { averageOf, finalGrade, gradeRemarks, subjectDisplayName, toNumber } from './helpers';
import type {
    LearningArea,
    ReportCardFormAttendanceMonth,
    ReportCardFormData,
    ReportCardFormGrade,
    ReportCardTemplate,
} from './types';

interface ReportCardEditorProps {
    form: InertiaForm<ReportCardFormData>;
    learningAreas: LearningArea[];
    subjectError?: string | null;
}

const TEMPLATE_OPTIONS: { value: ReportCardTemplate; name: string; description: string }[] = [
    {
        value: 'deped',
        name: 'DepEd',
        description: "The Learner's Performance Report format with the DepEd header and standard learning areas.",
    },
    {
        value: 'klase',
        name: 'Klase.',
        description: 'Our branded report card with the Klase logo and your own added subjects.',
    },
];

const inputBase =
    'h-9 w-full rounded-[6px] border bg-white px-2.5 text-[13px] text-ink placeholder:text-muted/55 transition-colors duration-150 focus:outline-none focus:ring-2';
const subjectInputClass =
    'h-7 w-full min-w-0 rounded-[4px] border border-transparent bg-transparent px-1 text-[11.5px] leading-snug text-ink-soft transition-colors duration-150 hover:border-line-strong focus:border-accent focus:bg-white focus:outline-none focus:ring-2 focus:ring-accent/15';

function inputClass(error?: string) {
    return `${inputBase} ${
        error
            ? 'border-[#c98177] focus:border-danger focus:ring-danger/15'
            : 'border-line-strong focus:border-accent focus:ring-accent/15'
    }`;
}

function Card({
    eyebrow,
    title,
    meta,
    children,
}: {
    eyebrow: string;
    title: string;
    meta?: string;
    children: ReactNode;
}) {
    return (
        <section className="overflow-hidden rounded-[10px] border border-line-strong bg-white shadow-[0_1px_2px_rgba(32,37,31,0.04)]">
            <div className="flex flex-wrap items-end justify-between gap-2 border-b border-line bg-[#FCFCFA] px-4 py-3.5 sm:px-5">
                <div>
                    <p className="font-mono text-[9px] uppercase tracking-[0.14em] text-muted">{eyebrow}</p>
                    <h2 className="mt-0.5 font-display text-[16px] font-semibold tracking-[-0.02em] text-ink">
                        {title}
                    </h2>
                </div>
                {meta ? <p className="font-mono text-[10.5px] text-muted">{meta}</p> : null}
            </div>
            <div className="p-4 sm:p-5">{children}</div>
        </section>
    );
}

interface FieldProps {
    label: string;
    value: string;
    onChange: (value: string) => void;
    error?: string;
    type?: string;
    inputMode?: 'text' | 'numeric';
    min?: number;
    max?: number;
    placeholder?: string;
    className?: string;
    autoComplete?: string;
}

function Field({
    label,
    value,
    onChange,
    error,
    type = 'text',
    inputMode,
    min,
    max,
    placeholder,
    className = '',
    autoComplete = 'off',
}: FieldProps) {
    const id = useId();
    const errorId = `${id}-error`;

    return (
        <div className={className}>
            <label htmlFor={id} className="block text-[11.5px] font-medium text-ink-soft">
                {label}
            </label>
            <input
                id={id}
                type={type}
                inputMode={inputMode}
                min={min}
                max={max}
                placeholder={placeholder}
                autoComplete={autoComplete}
                aria-invalid={error ? true : undefined}
                aria-describedby={error ? errorId : undefined}
                value={value}
                onChange={(event) => onChange(event.target.value)}
                className={`mt-1 ${inputClass(error)}`}
            />
            {error ? (
                <p id={errorId} className="mt-1 text-[11px] leading-snug text-danger">
                    {error}
                </p>
            ) : null}
        </div>
    );
}

function GradeInput({
    value,
    onChange,
    error,
    label,
}: {
    value: string;
    onChange: (value: string) => void;
    error?: string;
    label: string;
}) {
    return (
        <>
            <input
                type="number"
                inputMode="numeric"
                min={0}
                max={100}
                step={1}
                aria-label={label}
                aria-invalid={error ? true : undefined}
                title={error}
                placeholder="-"
                value={value}
                onChange={(event) => onChange(event.target.value)}
                className={`h-8 w-full rounded-[5px] border bg-white px-1 text-center font-mono text-[12px] text-ink placeholder:text-muted/50 focus:outline-none focus:ring-2 ${
                    error
                        ? 'border-[#c98177] focus:border-danger focus:ring-danger/15'
                        : 'border-line-strong focus:border-accent focus:ring-accent/15'
                }`}
            />
            {error ? <p className="mt-0.5 text-[10px] leading-tight text-danger">{error}</p> : null}
        </>
    );
}

function AttendanceInput({
    value,
    onChange,
    error,
    label,
}: {
    value: string;
    onChange: (value: string) => void;
    error?: string;
    label: string;
}) {
    return (
        <>
            <input
                type="number"
                inputMode="numeric"
                min={0}
                max={366}
                step={1}
                aria-label={label}
                aria-invalid={error ? true : undefined}
                title={error}
                placeholder="-"
                value={value}
                onChange={(event) => onChange(event.target.value)}
                className={`h-8 w-full rounded-[5px] border bg-white px-1.5 text-center font-mono text-[12px] text-ink placeholder:text-muted/50 focus:outline-none focus:ring-2 ${
                    error
                        ? 'border-[#c98177] focus:border-danger focus:ring-danger/15'
                        : 'border-line-strong focus:border-accent focus:ring-accent/15'
                }`}
            />
            {error ? <p className="mt-0.5 text-[10px] leading-tight text-danger">{error}</p> : null}
        </>
    );
}

function RemarksField({
    label,
    name,
    value,
    onChange,
    error,
}: {
    label: string;
    name: string;
    value: string;
    onChange: (value: string) => void;
    error?: string;
}) {
    const id = useId();

    return (
        <div>
            <label htmlFor={id} className="block text-[11.5px] font-medium text-ink-soft">
                {label}
            </label>
            <textarea
                id={id}
                name={name}
                rows={4}
                value={value}
                placeholder="Comments on the learner's progress this term."
                onChange={(event) => onChange(event.target.value)}
                className={`mt-1 min-h-[92px] w-full resize-y rounded-[6px] border bg-white px-3 py-2 text-[13px] leading-relaxed text-ink placeholder:text-muted/55 transition-colors duration-150 focus:outline-none focus:ring-2 ${
                    error
                        ? 'border-[#c98177] focus:border-danger focus:ring-danger/15'
                        : 'border-line-strong focus:border-accent focus:ring-accent/15'
                }`}
            />
            {error ? <p className="mt-1 text-[11px] leading-snug text-danger">{error}</p> : null}
        </div>
    );
}

export function ReportCardEditor({ form, learningAreas, subjectError }: ReportCardEditorProps) {
    const errors = form.errors as Record<string, string | undefined>;
    const errorFor = (key: string) => errors[key];
    const [subjectDraft, setSubjectDraft] = useState('');
    const [subjectDraftError, setSubjectDraftError] = useState<string | null>(null);

    function updateGrade(index: number, field: keyof Omit<ReportCardFormGrade, 'area'>, value: string) {
        form.setData((previous) => ({
            ...previous,
            grades: previous.grades.map((grade, gradeIndex) =>
                gradeIndex === index ? { ...grade, [field]: value } : grade,
            ),
        }));
    }

    function updateMonth(index: number, field: keyof Omit<ReportCardFormAttendanceMonth, 'month'>, value: string) {
        form.setData((previous) => ({
            ...previous,
            attendance: {
                months: previous.attendance.months.map((month, monthIndex) =>
                    monthIndex === index ? { ...month, [field]: value } : month,
                ),
            },
        }));
    }

    function addSubject() {
        const name = subjectDraft.trim().replace(/\s+/g, ' ');

        if (!name) {
            setSubjectDraftError('Enter a subject name.');
            return;
        }

        if (name.length > 100) {
            setSubjectDraftError('Subject names must be 100 characters or fewer.');
            return;
        }

        const lowered = name.toLowerCase();
        const existingNames = [
            ...learningAreas.flatMap((area) => [area.key.toLowerCase(), area.name.toLowerCase()]),
            ...learningAreas
                .filter((area) => !form.data.removedSubjects.includes(area.key))
                .map((area) => subjectDisplayName(area, form.data.subjectNames).toLowerCase()),
            ...form.data.subjects.map((subject) => subject.toLowerCase()),
        ];

        if (existingNames.includes(lowered)) {
            setSubjectDraftError('A subject with this name already exists.');
            return;
        }

        form.setData((previous) => ({
            ...previous,
            subjects: [...previous.subjects, name],
            grades: [...previous.grades, { area: name, term1: '', term2: '', term3: '' }],
        }));
        setSubjectDraft('');
        setSubjectDraftError(null);
    }

    function removeSubject(name: string) {
        form.setData((previous) => ({
            ...previous,
            subjects: previous.subjects.filter((subject) => subject !== name),
            grades: previous.grades.filter((grade) => grade.area !== name),
        }));
    }

    function removeCanonicalSubject(key: string) {
        form.setData((previous) => ({
            ...previous,
            removedSubjects: previous.removedSubjects.includes(key)
                ? previous.removedSubjects
                : [...previous.removedSubjects, key],
        }));
    }

    function restoreCanonicalSubject(key: string) {
        form.setData((previous) => ({
            ...previous,
            removedSubjects: previous.removedSubjects.filter((removed) => removed !== key),
        }));
    }

    function renameCanonicalSubject(key: string, value: string) {
        form.setData((previous) => ({
            ...previous,
            subjectNames: { ...previous.subjectNames, [key]: value },
        }));
    }

    function normalizeCanonicalSubjectName(key: string, defaultName: string) {
        form.setData((previous) => {
            const current = previous.subjectNames[key];
            if (current === undefined) return previous;

            const trimmed = current.trim();
            const subjectNames = { ...previous.subjectNames };

            if (!trimmed || trimmed.toLowerCase() === defaultName.toLowerCase()) {
                delete subjectNames[key];
            } else {
                subjectNames[key] = trimmed;
            }

            return { ...previous, subjectNames };
        });
    }

    function renameCustomSubject(customIndex: number, gradeIndex: number, value: string) {
        form.setData((previous) => ({
            ...previous,
            subjects: previous.subjects.map((subject, index) => (index === customIndex ? value : subject)),
            grades: previous.grades.map((grade, index) => (index === gradeIndex ? { ...grade, area: value } : grade)),
        }));
    }

    const canonicalAreas = new Map(learningAreas.map((area) => [area.key, area]));
    let nextCustomIndex = 0;
    const gradeRows = form.data.grades.map((grade, index) => {
        const area = canonicalAreas.get(grade.area) ?? null;
        const isCustom = area === null;
        const customIndex = isCustom ? nextCustomIndex++ : -1;

        return { grade, index, area, isCustom, customIndex };
    });
    const visibleGradeRows = gradeRows.filter((row) => {
        if (row.isCustom) return form.data.template === 'klase';

        return row.area !== null && !form.data.removedSubjects.includes(row.area.key);
    });
    const removedDefaults = learningAreas.filter((area) => form.data.removedSubjects.includes(area.key));
    const computedFinals = form.data.grades.map((grade) =>
        finalGrade(toNumber(grade.term1), toNumber(grade.term2), toNumber(grade.term3)),
    );
    const generalAverage = averageOf(visibleGradeRows.map((row) => computedFinals[row.index]));

    return (
        <div className="space-y-6">
            <Card eyebrow="Template" title="Report card design">
                <div className="grid gap-2 sm:grid-cols-2">
                    {TEMPLATE_OPTIONS.map((option) => {
                        const selected = form.data.template === option.value;

                        return (
                            <button
                                key={option.value}
                                type="button"
                                aria-pressed={selected}
                                onClick={() => form.setData('template', option.value)}
                                className={`rounded-[8px] border px-3.5 py-3 text-left transition-colors duration-150 ${
                                    selected
                                        ? 'border-accent bg-accent-soft ring-1 ring-accent/20'
                                        : 'border-line-strong bg-white hover:border-accent/60'
                                }`}
                            >
                                <span className="flex items-center justify-between gap-2">
                                    <span className="font-display text-[13.5px] font-semibold text-ink">
                                        {option.name}
                                    </span>
                                    {selected ? (
                                        <span className="font-mono text-[8.5px] uppercase tracking-[0.12em] text-accent">
                                            Selected
                                        </span>
                                    ) : null}
                                </span>
                                <span className="mt-1 block text-[11.5px] leading-snug text-muted">
                                    {option.description}
                                </span>
                            </button>
                        );
                    })}
                </div>
                <p className="mt-3 text-[11.5px] leading-snug text-muted">
                    {form.data.template === 'klase'
                        ? 'The Klase template uses your school name and added subjects. DepEd header fields are hidden.'
                        : 'The DepEd template uses the standard learning areas and DepEd header information.'}
                </p>
            </Card>

            <Card eyebrow="Learner" title="Learner details">
                <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                    <Field
                        label="LRN"
                        value={form.data.lrn}
                        onChange={(value) => form.setData('lrn', value)}
                        error={errorFor('lrn')}
                        inputMode="numeric"
                        placeholder="12-digit LRN"
                    />
                    <Field
                        label="Age"
                        value={form.data.age}
                        onChange={(value) => form.setData('age', value)}
                        error={errorFor('age')}
                        type="number"
                        inputMode="numeric"
                        min={0}
                        max={150}
                        placeholder="14"
                    />
                    <Field
                        label="Sex"
                        value={form.data.sex}
                        onChange={(value) => form.setData('sex', value)}
                        error={errorFor('sex')}
                        placeholder="Male / Female"
                    />
                    <Field
                        label="Grade level"
                        value={form.data.gradeLevel}
                        onChange={(value) => form.setData('gradeLevel', value)}
                        error={errorFor('gradeLevel')}
                        placeholder="Grade 9"
                    />
                    <Field
                        label="Track (SHS only)"
                        value={form.data.track}
                        onChange={(value) => form.setData('track', value)}
                        error={errorFor('track')}
                        placeholder="Academic"
                        className="col-span-2 sm:col-span-1"
                    />
                    <Field
                        label="School name"
                        value={form.data.schoolName}
                        onChange={(value) => form.setData('schoolName', value)}
                        error={errorFor('schoolName')}
                        placeholder="School"
                        className="col-span-2 sm:col-span-3"
                    />
                    {form.data.template === 'deped' ? (
                        <>
                            <Field
                                label="Region"
                                value={form.data.region}
                                onChange={(value) => form.setData('region', value)}
                                error={errorFor('region')}
                                placeholder="Region I"
                            />
                            <Field
                                label="Division"
                                value={form.data.division}
                                onChange={(value) => form.setData('division', value)}
                                error={errorFor('division')}
                                placeholder="Schools Division Office"
                            />
                            <Field
                                label="District"
                                value={form.data.district}
                                onChange={(value) => form.setData('district', value)}
                                error={errorFor('district')}
                                placeholder="District"
                            />
                            <Field
                                label="Municipality / City, Province"
                                value={form.data.municipality}
                                onChange={(value) => form.setData('municipality', value)}
                                error={errorFor('municipality')}
                                placeholder="Municipality/City, Province"
                                className="col-span-2 sm:col-span-3"
                            />
                        </>
                    ) : null}
                </div>
            </Card>

            <Card
                eyebrow="Grades"
                title="Learning progress and achievement"
                meta={generalAverage !== null ? `General average ${generalAverage}` : 'No final grades yet'}
            >
                <p className="mb-3 text-[12px] leading-relaxed text-muted">
                    Enter a grade from 0 to 100 for each term. Final grade and remarks are computed once all three terms
                    are filled in. Rename a subject inline or remove it from the report card.
                </p>
                {subjectError ? (
                    <p
                        id="report-card-subject-error"
                        role="alert"
                        className="mb-3 rounded-[6px] border border-[#e3c4bf] bg-danger-soft px-3 py-2 text-[11.5px] leading-snug text-danger"
                    >
                        {subjectError}
                    </p>
                ) : null}
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[440px] table-fixed border-collapse text-left">
                        <colgroup>
                            <col />
                            <col className="w-[52px]" />
                            <col className="w-[52px]" />
                            <col className="w-[52px]" />
                            <col className="w-[46px]" />
                            <col className="w-[58px]" />
                        </colgroup>
                        <thead>
                            <tr className="border-b border-line text-[10px] font-semibold uppercase tracking-[0.06em] text-muted">
                                <th className="pb-2 pr-2 font-semibold">Learning area</th>
                                <th className="pb-2 text-center font-semibold">T1</th>
                                <th className="pb-2 text-center font-semibold">T2</th>
                                <th className="pb-2 text-center font-semibold">T3</th>
                                <th className="pb-2 text-center font-semibold">Final</th>
                                <th className="pb-2 text-center font-semibold">Remarks</th>
                            </tr>
                        </thead>
                        <tbody>
                            {visibleGradeRows.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="py-5 text-center text-[12px] text-muted">
                                        No subjects yet. Add a subject or restore a removed default subject.
                                    </td>
                                </tr>
                            ) : null}
                            {visibleGradeRows.map((row, rowIndex) => {
                                const { grade, index, area, isCustom, customIndex } = row;
                                const previous = visibleGradeRows[rowIndex - 1];
                                const previousArea = previous?.area ?? null;
                                const final = computedFinals[index];
                                const remarks = gradeRemarks(final);
                                const isCoreStart = rowIndex === 0 && area?.group === 'core';
                                const showElectiveHeading =
                                    area?.group === 'elective' && previousArea?.group !== 'elective';
                                const showCustomHeading = isCustom && !previous?.isCustom;
                                const showSubgroupHeading =
                                    Boolean(area?.subgroup) && previousArea?.subgroup !== area?.subgroup;
                                const subjectName = area
                                    ? subjectDisplayName(area, form.data.subjectNames)
                                    : grade.area;
                                const label = `${subjectName.trim() || 'Subject'} term`;
                                const removeLabel = area
                                    ? subjectDisplayName(area, form.data.subjectNames)
                                    : grade.area || 'subject';

                                return (
                                    <Fragment key={index}>
                                        {isCoreStart ? (
                                            <tr className="border-b border-line/80">
                                                <td
                                                    colSpan={6}
                                                    className="pt-2.5 pb-1 text-[11.5px] font-semibold text-ink"
                                                >
                                                    Core Subjects
                                                </td>
                                            </tr>
                                        ) : null}
                                        {showElectiveHeading ? (
                                            <tr className="border-b border-line/80">
                                                <td
                                                    colSpan={6}
                                                    className="pt-3 pb-1 text-[11.5px] font-semibold text-ink"
                                                >
                                                    Elective Subjects
                                                </td>
                                            </tr>
                                        ) : null}
                                        {showCustomHeading ? (
                                            <tr className="border-b border-line/80">
                                                <td
                                                    colSpan={6}
                                                    className="pt-3 pb-1 text-[11.5px] font-semibold text-ink"
                                                >
                                                    Additional Subjects
                                                </td>
                                            </tr>
                                        ) : null}
                                        {showSubgroupHeading ? (
                                            <tr className="border-b border-line/80">
                                                <td colSpan={6} className="py-1.5 text-[11.5px] text-ink-soft">
                                                    {area?.subgroup}
                                                </td>
                                            </tr>
                                        ) : null}
                                        <tr className="border-b border-line/70 last:border-b-0">
                                            <td className={`py-1.5 pr-2 align-top ${area?.subgroup ? 'pl-4' : ''}`}>
                                                <div className="flex items-center gap-1">
                                                    {isCustom ? (
                                                        <input
                                                            type="text"
                                                            aria-label={`Custom subject name ${customIndex + 1}`}
                                                            value={grade.area}
                                                            maxLength={100}
                                                            onChange={(event) =>
                                                                renameCustomSubject(
                                                                    customIndex,
                                                                    index,
                                                                    event.target.value,
                                                                )
                                                            }
                                                            className={subjectInputClass}
                                                        />
                                                    ) : area ? (
                                                        <input
                                                            type="text"
                                                            aria-label={`Subject name for ${area.name}`}
                                                            value={form.data.subjectNames[area.key] ?? area.name}
                                                            maxLength={100}
                                                            onChange={(event) =>
                                                                renameCanonicalSubject(area.key, event.target.value)
                                                            }
                                                            onBlur={() =>
                                                                normalizeCanonicalSubjectName(area.key, area.name)
                                                            }
                                                            className={`${subjectInputClass} ${area.subgroup ? 'italic' : ''}`}
                                                        />
                                                    ) : null}
                                                    <button
                                                        type="button"
                                                        onClick={() => {
                                                            if (area) removeCanonicalSubject(area.key);
                                                            else removeSubject(grade.area);
                                                        }}
                                                        aria-label={`Remove ${removeLabel}`}
                                                        title="Remove subject"
                                                        className="inline-flex size-6 shrink-0 items-center justify-center rounded-[4px] text-muted transition-colors duration-150 hover:bg-danger-soft hover:text-danger"
                                                    >
                                                        <Trash2 className="size-3.5" strokeWidth={1.75} />
                                                    </button>
                                                </div>
                                            </td>
                                            <td className="px-0.5 py-1.5 align-top">
                                                <GradeInput
                                                    label={`${label} 1`}
                                                    value={grade.term1}
                                                    onChange={(value) => updateGrade(index, 'term1', value)}
                                                    error={errorFor(`grades.${index}.term1`)}
                                                />
                                            </td>
                                            <td className="px-0.5 py-1.5 align-top">
                                                <GradeInput
                                                    label={`${label} 2`}
                                                    value={grade.term2}
                                                    onChange={(value) => updateGrade(index, 'term2', value)}
                                                    error={errorFor(`grades.${index}.term2`)}
                                                />
                                            </td>
                                            <td className="px-0.5 py-1.5 align-top">
                                                <GradeInput
                                                    label={`${label} 3`}
                                                    value={grade.term3}
                                                    onChange={(value) => updateGrade(index, 'term3', value)}
                                                    error={errorFor(`grades.${index}.term3`)}
                                                />
                                            </td>
                                            <td className="px-0.5 py-1.5 text-center align-top font-mono text-[12px] text-ink">
                                                {final !== null ? final : <span className="text-muted/60">-</span>}
                                            </td>
                                            <td
                                                className={`px-0.5 py-1.5 text-center align-top text-[11px] font-medium ${
                                                    remarks === 'Failed'
                                                        ? 'text-danger'
                                                        : remarks === 'Passed'
                                                          ? 'text-accent'
                                                          : 'text-muted/60'
                                                }`}
                                            >
                                                {remarks ?? '-'}
                                            </td>
                                        </tr>
                                    </Fragment>
                                );
                            })}
                        </tbody>
                    </table>
                </div>

                {removedDefaults.length > 0 ? (
                    <div className="mt-3 flex flex-wrap items-center gap-2 rounded-[8px] border border-line bg-[#FCFCFA] px-3 py-2.5">
                        <span className="font-mono text-[9px] uppercase tracking-[0.14em] text-muted">
                            Removed subjects
                        </span>
                        {removedDefaults.map((area) => (
                            <button
                                key={area.key}
                                type="button"
                                onClick={() => restoreCanonicalSubject(area.key)}
                                className="inline-flex items-center gap-1 rounded-full border border-line-strong bg-white px-2.5 py-1 text-[11px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent"
                            >
                                <RotateCcw className="size-3" strokeWidth={1.75} />
                                Restore {subjectDisplayName(area, form.data.subjectNames)}
                            </button>
                        ))}
                    </div>
                ) : null}

                {form.data.template === 'klase' ? (
                    <div className="mt-4 rounded-[8px] border border-dashed border-line-strong bg-[#FCFCFA] p-3">
                        <p className="font-mono text-[9px] uppercase tracking-[0.14em] text-muted">
                            Additional subjects
                        </p>
                        <p className="mt-1 text-[11.5px] leading-snug text-muted">
                            Add your own subjects for the Klase template. They appear as additional rows on the report
                            card and can be renamed or removed above.
                        </p>
                        <div className="mt-2.5 flex flex-wrap gap-2">
                            <input
                                type="text"
                                aria-label="New subject name"
                                placeholder="e.g. Research or Robotics"
                                value={subjectDraft}
                                maxLength={100}
                                onChange={(event) => {
                                    setSubjectDraft(event.target.value);
                                    if (subjectDraftError) setSubjectDraftError(null);
                                }}
                                onKeyDown={(event) => {
                                    if (event.key === 'Enter') {
                                        event.preventDefault();
                                        addSubject();
                                    }
                                }}
                                className={`min-w-0 flex-1 ${inputClass(subjectDraftError ?? undefined)}`}
                            />
                            <button
                                type="button"
                                onClick={addSubject}
                                className="inline-flex h-9 items-center justify-center gap-1.5 rounded-[6px] bg-accent px-3.5 text-[12.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c]"
                            >
                                <Plus className="size-4" strokeWidth={2} />
                                Add subject
                            </button>
                        </div>
                        {subjectDraftError ? (
                            <p className="mt-1.5 text-[11px] leading-snug text-danger">{subjectDraftError}</p>
                        ) : null}
                    </div>
                ) : null}
            </Card>

            <Card eyebrow="Comments" title="Teacher's comments / remarks">
                <div className="space-y-3">
                    <RemarksField
                        label="Term 1"
                        name="term1Remarks"
                        value={form.data.term1Remarks}
                        onChange={(value) => form.setData('term1Remarks', value)}
                        error={errorFor('term1Remarks')}
                    />
                    <RemarksField
                        label="Term 2"
                        name="term2Remarks"
                        value={form.data.term2Remarks}
                        onChange={(value) => form.setData('term2Remarks', value)}
                        error={errorFor('term2Remarks')}
                    />
                    <RemarksField
                        label="Term 3"
                        name="term3Remarks"
                        value={form.data.term3Remarks}
                        onChange={(value) => form.setData('term3Remarks', value)}
                        error={errorFor('term3Remarks')}
                    />
                </div>
            </Card>

            <Card eyebrow="Attendance" title="Attendance record">
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[300px] table-fixed border-collapse text-left">
                        <colgroup>
                            <col className="w-[52px]" />
                            <col />
                            <col />
                            <col />
                        </colgroup>
                        <thead>
                            <tr className="border-b border-line text-[10px] font-semibold uppercase tracking-[0.06em] text-muted">
                                <th className="pb-2 font-semibold">Month</th>
                                <th className="pb-2 text-center font-semibold">Class days</th>
                                <th className="pb-2 text-center font-semibold">Present</th>
                                <th className="pb-2 text-center font-semibold">Absent</th>
                            </tr>
                        </thead>
                        <tbody>
                            {form.data.attendance.months.map((month, index) => (
                                <tr key={month.month} className="border-b border-line/70 last:border-b-0">
                                    <td className="py-1 pr-2 text-[12px] font-medium text-ink-soft">{month.month}</td>
                                    <td className="px-1 py-1 align-top">
                                        <AttendanceInput
                                            label={`${month.month} class days`}
                                            value={month.classDays}
                                            onChange={(value) => updateMonth(index, 'classDays', value)}
                                            error={errorFor(`attendance.months.${index}.classDays`)}
                                        />
                                    </td>
                                    <td className="px-1 py-1 align-top">
                                        <AttendanceInput
                                            label={`${month.month} days present`}
                                            value={month.daysPresent}
                                            onChange={(value) => updateMonth(index, 'daysPresent', value)}
                                            error={errorFor(`attendance.months.${index}.daysPresent`)}
                                        />
                                    </td>
                                    <td className="px-1 py-1 align-top">
                                        <AttendanceInput
                                            label={`${month.month} days absent`}
                                            value={month.daysAbsent}
                                            onChange={(value) => updateMonth(index, 'daysAbsent', value)}
                                            error={errorFor(`attendance.months.${index}.daysAbsent`)}
                                        />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </Card>
        </div>
    );
}

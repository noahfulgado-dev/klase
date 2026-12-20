import { Head, Link, router, useForm } from '@inertiajs/react';
import { CheckCircle2, FileText, Printer, Save, Users } from 'lucide-react';
import { useId } from 'react';
import type { FormEvent } from 'react';

import { WorkspaceShell } from '../components/dashboard/WorkspaceShell';
import { ReportCardEditor } from '../components/report_cards/ReportCardEditor';
import { ReportCardPreview } from '../components/report_cards/ReportCardPreview';
import { buildReportCardFormData, subjectValidationError, toNumber } from '../components/report_cards/helpers';
import type {
    LearningArea,
    ReportCardClassroom,
    ReportCardData,
    ReportCardFormData,
    ReportCardStudent,
} from '../components/report_cards/types';
import type { AuthUser } from '../types';

interface ReportCardsProps {
    auth: { user: AuthUser };
    status: string | null;
    classrooms: ReportCardClassroom[];
    selectedClass: ReportCardClassroom | null;
    students: ReportCardStudent[];
    selectedStudent: ReportCardStudent | null;
    reportCard: ReportCardData | null;
    learningAreas: LearningArea[];
    attendanceMonths: string[];
}

const selectClass =
    'mt-1 h-10 w-full rounded-[6px] border border-line-strong bg-white px-2.5 text-[13px] text-ink transition-colors duration-150 focus:border-accent focus:outline-none focus:ring-2 focus:ring-accent/15 disabled:cursor-not-allowed disabled:bg-[#fafaf7] disabled:text-muted';

export default function ReportCards({
    auth,
    status,
    classrooms,
    selectedClass,
    students,
    selectedStudent,
    reportCard,
    learningAreas,
    attendanceMonths,
}: ReportCardsProps) {
    const user = auth.user;
    const classSelectId = useId();
    const studentSelectId = useId();

    const form = useForm<ReportCardFormData>(buildReportCardFormData(reportCard, learningAreas, attendanceMonths));

    form.transform((data) => ({
        lrn: data.lrn,
        age: toNumber(data.age),
        sex: data.sex,
        gradeLevel: data.gradeLevel,
        track: data.track,
        region: data.region,
        division: data.division,
        district: data.district,
        municipality: data.municipality,
        schoolName: data.schoolName,
        template: data.template,
        subjects: data.subjects,
        removedSubjects: data.removedSubjects,
        subjectNames: data.subjectNames,
        term1Remarks: data.term1Remarks,
        term2Remarks: data.term2Remarks,
        term3Remarks: data.term3Remarks,
        attendance: {
            months: data.attendance.months.map((month) => ({
                month: month.month,
                classDays: toNumber(month.classDays),
                daysPresent: toNumber(month.daysPresent),
                daysAbsent: toNumber(month.daysAbsent),
            })),
        },
        grades: data.grades.map((grade) => ({
            area: grade.area,
            term1: toNumber(grade.term1),
            term2: toNumber(grade.term2),
            term3: toNumber(grade.term3),
        })),
    }));

    function selectClassroom(value: string) {
        if (!value) return;
        router.get('/report-cards', { class: value }, { preserveState: false, preserveScroll: true });
    }

    function selectStudent(value: string) {
        if (!value || !selectedClass) return;
        router.get(
            '/report-cards',
            { class: selectedClass.id, student: value },
            { preserveState: false, preserveScroll: true },
        );
    }

    const subjectError = subjectValidationError(form.data, learningAreas);

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (!selectedStudent) return;
        if (subjectError) {
            document.getElementById('report-card-subject-error')?.scrollIntoView({
                behavior: 'smooth',
                block: 'center',
            });
            return;
        }
        form.put(`/report-cards/${selectedStudent.id}`, { preserveScroll: true });
    }

    const errorMessages = Array.from(
        new Set(
            Object.values(form.errors as Record<string, string | undefined>).filter((message): message is string =>
                Boolean(message),
            ),
        ),
    );

    function openPdf() {
        if (!selectedStudent) return;
        if (subjectError) {
            document.getElementById('report-card-subject-error')?.scrollIntoView({
                behavior: 'smooth',
                block: 'center',
            });
            return;
        }

        const pdfUrl = `/report-cards/${selectedStudent.id}/pdf`;

        if (!form.isDirty) {
            window.open(pdfUrl, '_blank', 'noopener,noreferrer');
            return;
        }

        const tab = window.open('about:blank', '_blank');
        form.put(`/report-cards/${selectedStudent.id}`, {
            preserveScroll: true,
            onSuccess: () => {
                if (tab) {
                    tab.opener = null;
                    tab.location.href = pdfUrl;
                } else {
                    window.location.href = pdfUrl;
                }
            },
            onError: () => {
                tab?.close();
            },
        });
    }

    const canEdit = selectedClass !== null && selectedStudent !== null;
    const hasStudents = students.length > 0;

    return (
        <>
            <Head title="Report cards - Klase" />

            <WorkspaceShell user={user} hasClasses={classrooms.length > 0} wide>
                <form onSubmit={submit} noValidate className="space-y-6 print:space-y-0">
                    <header className="flex flex-wrap items-end justify-between gap-4 print:hidden">
                        <div>
                            <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-accent">
                                Workspace - Learner records
                            </p>
                            <h1 className="mt-2 font-display text-[28px] font-semibold leading-[1.1] tracking-[-0.035em] text-ink sm:text-[34px]">
                                Report cards
                            </h1>
                            <p className="mt-2 max-w-[58ch] text-[14px] leading-[1.65] text-muted">
                                Prepare a Learner's Performance Report for each student with term grades, attendance,
                                and your remarks. Choose between the DepEd template and our branded Klase template.
                            </p>
                        </div>

                        {canEdit ? (
                            <div className="flex flex-wrap items-center gap-2.5">
                                <button
                                    type="button"
                                    onClick={openPdf}
                                    className="inline-flex h-9 items-center justify-center gap-1.5 rounded-[6px] border border-line-strong bg-white px-3.5 text-[12.5px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent"
                                >
                                    <Printer className="size-4" strokeWidth={1.75} />
                                    Print / Save PDF
                                </button>
                                <button
                                    type="submit"
                                    disabled={form.processing}
                                    className="inline-flex h-9 items-center justify-center gap-1.5 rounded-[6px] bg-accent px-4 text-[12.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c] disabled:cursor-not-allowed disabled:opacity-70"
                                >
                                    <Save className="size-4" strokeWidth={1.75} />
                                    {form.processing ? 'Saving...' : 'Save report card'}
                                </button>
                            </div>
                        ) : null}
                    </header>

                    {status ? (
                        <div
                            role="status"
                            className="flex items-start gap-2.5 rounded-[8px] border border-[#cdddcb] bg-accent-soft px-4 py-3 text-[13px] leading-relaxed text-accent-deep print:hidden"
                        >
                            <CheckCircle2 className="mt-0.5 size-4 shrink-0 text-accent" strokeWidth={2} />
                            {status}
                        </div>
                    ) : null}

                    {form.hasErrors && errorMessages.length > 0 ? (
                        <div
                            role="alert"
                            className="rounded-[8px] border border-[#e3c4bf] bg-danger-soft px-4 py-3 text-[13px] leading-relaxed text-danger print:hidden"
                        >
                            <p className="font-medium">Please check the highlighted fields.</p>
                            <ul className="mt-1 list-disc space-y-0.5 pl-4 text-[12px]">
                                {errorMessages.slice(0, 4).map((message) => (
                                    <li key={message}>{message}</li>
                                ))}
                            </ul>
                        </div>
                    ) : null}

                    {classrooms.length === 0 || selectedClass === null ? (
                        <section className="rounded-[10px] border border-dashed border-line-strong bg-white px-6 py-14 text-center">
                            <span className="mx-auto flex size-11 items-center justify-center rounded-full bg-accent-soft text-accent">
                                <FileText className="size-5" strokeWidth={1.75} />
                            </span>
                            <h2 className="mt-4 font-display text-[20px] font-semibold tracking-[-0.025em] text-ink">
                                No classes yet
                            </h2>
                            <p className="mx-auto mt-2 max-w-[46ch] text-[13.5px] leading-[1.7] text-muted">
                                Add a class and its student masterlist first. Report cards are prepared per student
                                inside a class.
                            </p>
                            <Link
                                href="/dashboard"
                                className="mt-5 inline-flex h-9 items-center justify-center rounded-[6px] bg-accent px-4 text-[12.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c]"
                            >
                                Go to dashboard
                            </Link>
                        </section>
                    ) : (
                        <>
                            <section className="flex flex-wrap items-end gap-4 rounded-[10px] border border-line-strong bg-white px-4 py-4 shadow-[0_1px_2px_rgba(32,37,31,0.04)] sm:px-5 print:hidden">
                                <div className="min-w-[220px] flex-1">
                                    <label
                                        htmlFor={classSelectId}
                                        className="block font-mono text-[9.5px] uppercase tracking-[0.14em] text-muted"
                                    >
                                        Class
                                    </label>
                                    <select
                                        id={classSelectId}
                                        value={selectedClass.id}
                                        onChange={(event) => selectClassroom(event.target.value)}
                                        className={selectClass}
                                    >
                                        {classrooms.map((classroom) => (
                                            <option key={classroom.id} value={classroom.id}>
                                                {classroom.name} - {classroom.section} (S.Y. {classroom.schoolYear})
                                            </option>
                                        ))}
                                    </select>
                                </div>

                                <div className="min-w-[200px] flex-1">
                                    <label
                                        htmlFor={studentSelectId}
                                        className="block font-mono text-[9.5px] uppercase tracking-[0.14em] text-muted"
                                    >
                                        Student
                                    </label>
                                    <select
                                        id={studentSelectId}
                                        value={selectedStudent?.id ?? ''}
                                        disabled={!hasStudents}
                                        onChange={(event) => selectStudent(event.target.value)}
                                        className={selectClass}
                                    >
                                        {students.map((student) => (
                                            <option key={student.id} value={student.id}>
                                                {student.name}
                                            </option>
                                        ))}
                                    </select>
                                </div>

                                <p className="pb-2 text-[11.5px] text-muted">
                                    {selectedClass.studentsCount}{' '}
                                    {selectedClass.studentsCount === 1 ? 'student' : 'students'} in this class
                                </p>
                            </section>

                            {!hasStudents || selectedStudent === null ? (
                                <section className="rounded-[10px] border border-dashed border-line-strong bg-white px-6 py-14 text-center">
                                    <span className="mx-auto flex size-11 items-center justify-center rounded-full bg-accent-soft text-accent">
                                        <Users className="size-5" strokeWidth={1.75} />
                                    </span>
                                    <h2 className="mt-4 font-display text-[20px] font-semibold tracking-[-0.025em] text-ink">
                                        No students in this class yet
                                    </h2>
                                    <p className="mx-auto mt-2 max-w-[46ch] text-[13.5px] leading-[1.7] text-muted">
                                        Add students to {selectedClass.name} from the gradebook, then come back here to
                                        fill in their report cards.
                                    </p>
                                    <Link
                                        href={`/dashboard?class=${selectedClass.id}#gradebook`}
                                        className="mt-5 inline-flex h-9 items-center justify-center rounded-[6px] bg-accent px-4 text-[12.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c]"
                                    >
                                        Open gradebook
                                    </Link>
                                </section>
                            ) : (
                                <div className="grid items-start gap-6 2xl:grid-cols-[minmax(0,540px)_minmax(0,1fr)] print:block">
                                    <div className="min-w-0 space-y-6 print:hidden">
                                        <ReportCardEditor
                                            form={form}
                                            learningAreas={learningAreas}
                                            subjectError={subjectError}
                                        />

                                        <div className="flex flex-wrap items-center justify-between gap-3 rounded-[10px] border border-line-strong bg-white px-4 py-3.5 sm:px-5">
                                            <p className="text-[12px] leading-snug text-muted">
                                                {form.isDirty ? 'You have unsaved changes.' : 'All changes are saved.'}
                                            </p>
                                            <button
                                                type="submit"
                                                disabled={form.processing}
                                                className="inline-flex h-9 items-center justify-center gap-1.5 rounded-[6px] bg-accent px-4 text-[12.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c] disabled:cursor-not-allowed disabled:opacity-70"
                                            >
                                                <Save className="size-4" strokeWidth={1.75} />
                                                {form.processing ? 'Saving...' : 'Save report card'}
                                            </button>
                                        </div>
                                    </div>

                                    <div className="min-w-0">
                                        <div className="mb-3 flex flex-wrap items-center justify-between gap-2 print:hidden">
                                            <div>
                                                <p className="font-mono text-[9.5px] uppercase tracking-[0.14em] text-accent">
                                                    Live preview
                                                </p>
                                                <p className="mt-0.5 text-[12px] text-muted">
                                                    {form.data.template === 'klase' ? 'Klase' : 'DepEd'} template - two
                                                    A4 pages - {selectedStudent.name}
                                                </p>
                                            </div>
                                            <button
                                                type="button"
                                                onClick={openPdf}
                                                className="inline-flex h-8 items-center justify-center gap-1.5 rounded-[6px] border border-line-strong bg-white px-3 text-[12px] font-medium text-ink-soft transition-colors duration-150 hover:border-accent hover:text-accent"
                                            >
                                                <Printer className="size-3.5" strokeWidth={1.75} />
                                                Print / Save PDF
                                            </button>
                                        </div>

                                        <ReportCardPreview
                                            classroom={selectedClass}
                                            studentName={selectedStudent.name}
                                            teacherName={user.name}
                                            learningAreas={learningAreas}
                                            form={form.data}
                                        />
                                    </div>
                                </div>
                            )}
                        </>
                    )}
                </form>
            </WorkspaceShell>
        </>
    );
}

import type { ReactNode } from 'react';

import { averageOf, finalGrade, gradeRemarks, subjectDisplayName, toNumber } from './helpers';
import type { LearningArea, ReportCardClassroom, ReportCardFormData } from './types';

const DESCRIPTORS = [
    { scale: '90-100', description: 'Advancing', remarks: 'Passed' },
    { scale: '80-89', description: 'Benchmarking', remarks: 'Passed' },
    { scale: '75-79', description: 'Connecting', remarks: 'Passed' },
    { scale: '65-74', description: 'Developing', remarks: 'Failed' },
    { scale: '0-64', description: 'Emerging', remarks: 'Failed' },
];

const cell = 'border border-[#c3cdc4] px-1.5 py-[4px] align-middle leading-[1.2]';
const line = 'block min-w-0 flex-1 border-b border-[#9aa79b] px-1 leading-[1.3]';

function Line({ value, className = '' }: { value?: string; className?: string }) {
    return <span className={`${line} ${className}`}>{value || '\u00A0'}</span>;
}

function BrandHeading({ children, className = '' }: { children: ReactNode; className?: string }) {
    return (
        <h3
            className={`text-center font-display text-[11.5px] font-bold uppercase leading-tight tracking-[0.06em] text-[#2b4436] ${className}`}
        >
            {children}
        </h3>
    );
}

function sumMonths(values: string[]): number | null {
    const numbers = values.map(toNumber).filter((value): value is number => value !== null);
    if (numbers.length === 0) return null;

    return numbers.reduce((sum, value) => sum + value, 0);
}

function totalOrBlank(value: number | null): string {
    return value !== null ? String(value) : '';
}

interface KlaseGradeRow {
    key: string;
    name: string;
    group: 'core' | 'elective' | 'custom';
    subgroup: string | null;
    term1: number | null;
    term2: number | null;
    term3: number | null;
    final: number | null;
    remarks: string | null;
}

interface KlaseReportCardProps {
    classroom: ReportCardClassroom;
    studentName: string;
    teacherName: string;
    learningAreas: LearningArea[];
    form: ReportCardFormData;
}

export function KlaseReportCard({ classroom, studentName, teacherName, learningAreas, form }: KlaseReportCardProps) {
    function buildRow(
        key: string,
        name: string,
        group: KlaseGradeRow['group'],
        subgroup: string | null,
    ): KlaseGradeRow {
        const grade = form.grades.find((entry) => entry.area === key);
        const term1 = toNumber(grade?.term1 ?? '');
        const term2 = toNumber(grade?.term2 ?? '');
        const term3 = toNumber(grade?.term3 ?? '');
        const final = finalGrade(term1, term2, term3);

        return { key, name, group, subgroup, term1, term2, term3, final, remarks: gradeRemarks(final) };
    }

    const customSubjects = form.subjects.filter((subject, index, list) => {
        const trimmed = subject.trim();
        if (!trimmed) return false;

        const lowered = trimmed.toLowerCase();
        if (list.findIndex((value) => value.trim().toLowerCase() === lowered) !== index) return false;

        return !learningAreas.some((area) => area.key.toLowerCase() === lowered || area.name.toLowerCase() === lowered);
    });

    const grades: KlaseGradeRow[] = [
        ...learningAreas
            .filter((area) => !form.removedSubjects.includes(area.key))
            .map((area) => buildRow(area.key, subjectDisplayName(area, form.subjectNames), area.group, area.subgroup)),
        ...customSubjects.map((subject) => buildRow(subject, subject.trim(), 'custom', null)),
    ];
    const generalAverage = averageOf(grades.map((grade) => grade.final));

    const schoolName = form.schoolName.trim() || 'School name';
    const adviser = teacherName.trim().toUpperCase();
    const months = form.attendance.months;

    return (
        <>
            {/* Page 1 */}
            <article
                className="report-card-sheet font-sans text-[12px] leading-[1.3] text-[#20251f]"
                aria-label="Klase Learner's Performance Report, page 1"
            >
                <header className="flex items-start justify-between gap-4 border-b-2 border-[#466b56] pb-2.5">
                    <div>
                        <p className="font-display text-[25px] font-bold leading-none tracking-[-0.05em] text-[#20251f]">
                            Klase<span className="text-[#466b56]">.</span>
                        </p>
                        <p className="mt-1.5 font-mono text-[7px] uppercase tracking-[0.16em] text-[#6c7369]">
                            Academic records
                        </p>
                    </div>
                    <div className="text-right text-[10.5px] leading-[1.45]">
                        <p className="font-display text-[12.5px] font-semibold tracking-[-0.01em] text-[#20251f]">
                            {schoolName}
                        </p>
                        <p className="text-[#6c7369]">{classroom.section}</p>
                    </div>
                </header>

                <div className="mt-3 text-center">
                    <h1 className="font-display text-[16.5px] font-bold uppercase leading-tight tracking-[0.03em] text-[#20251f]">
                        Learner's Performance Report
                    </h1>
                    <p className="mt-0.5 text-[10.5px] text-[#6c7369]">School Year {classroom.schoolYear}</p>
                </div>

                <div className="mt-3 space-y-1.5 text-[10.5px]">
                    <div className="grid grid-cols-12 gap-x-3">
                        <div className="col-span-6 flex items-baseline gap-1">
                            <span className="shrink-0 text-[#3b423a]">Name:</span>
                            <Line value={studentName} />
                        </div>
                        <div className="col-span-2 flex items-baseline gap-1">
                            <span className="shrink-0 text-[#3b423a]">Age:</span>
                            <Line value={form.age.trim()} />
                        </div>
                        <div className="col-span-4 flex items-baseline gap-1">
                            <span className="shrink-0 text-[#3b423a]">Sex:</span>
                            <Line value={form.sex.trim()} />
                        </div>
                    </div>
                    <div className="grid grid-cols-12 gap-x-3">
                        <div className="col-span-6 flex items-baseline gap-1">
                            <span className="shrink-0 text-[#3b423a]">LRN:</span>
                            <Line value={form.lrn.trim()} />
                        </div>
                        <div className="col-span-2 flex items-baseline gap-1">
                            <span className="shrink-0 text-[#3b423a]">Grade:</span>
                            <Line value={form.gradeLevel.trim()} />
                        </div>
                        <div className="col-span-4 flex items-baseline gap-1">
                            <span className="shrink-0 text-[#3b423a]">Section:</span>
                            <Line value={classroom.section} />
                        </div>
                    </div>
                    <div className="grid grid-cols-12 gap-x-3">
                        <div className="col-span-6 flex items-baseline gap-1">
                            <span className="shrink-0 text-[#3b423a]">Track (SHS only)</span>
                            <Line value={form.track.trim()} />
                        </div>
                    </div>
                </div>

                <div className="mt-3 text-[10.5px] leading-[1.55] text-[#3b423a]">
                    <p>Dear Parents,</p>
                    <p className="indent-8 text-justify">
                        This Performance Report shows the ability and progress your child has made in the different
                        learning areas as well as his/her core values.
                    </p>
                    <p className="indent-8 text-justify">
                        The school welcomes you should you desire to know more about your child's progress.
                    </p>
                </div>

                <BrandHeading className="mt-3.5">Learning Progress and Achievement</BrandHeading>

                <table className="mt-1.5 w-full table-fixed border-collapse text-[10.5px]">
                    <colgroup>
                        <col className="w-[42%]" />
                        <col className="w-[8.5%]" />
                        <col className="w-[8.5%]" />
                        <col className="w-[8.5%]" />
                        <col className="w-[15%]" />
                        <col className="w-[17.5%]" />
                    </colgroup>
                    <thead>
                        <tr className="bg-[#e9efe9] text-[#2b4436]">
                            <th rowSpan={2} className={`${cell} text-center font-bold`}>
                                Learning Areas
                            </th>
                            <th colSpan={3} className={`${cell} text-center font-bold`}>
                                TERM
                            </th>
                            <th rowSpan={2} className={`${cell} text-center font-bold leading-[1.1]`}>
                                Final
                                <br />
                                Grade
                            </th>
                            <th rowSpan={2} className={`${cell} text-center font-bold`}>
                                Remarks
                            </th>
                        </tr>
                        <tr className="bg-[#e9efe9] text-[#2b4436]">
                            <th className={`${cell} text-center font-bold`}>1</th>
                            <th className={`${cell} text-center font-bold`}>2</th>
                            <th className={`${cell} text-center font-bold`}>3</th>
                        </tr>
                    </thead>
                    <tbody>
                        {grades.map((grade, index) => {
                            const previous = grades[index - 1];
                            const showElectiveHeading = grade.group === 'elective' && previous?.group !== 'elective';
                            const showCustomHeading = grade.group === 'custom' && previous?.group !== 'custom';
                            const showSubgroupHeading =
                                grade.subgroup !== null && previous?.subgroup !== grade.subgroup;

                            return (
                                <FragmentRow key={grade.key}>
                                    {index === 0 && grade.group === 'core' ? (
                                        <tr>
                                            <td className={`${cell} font-bold text-[#2b4436]`}>Core Subjects</td>
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                        </tr>
                                    ) : null}
                                    {showElectiveHeading ? (
                                        <tr>
                                            <td className={`${cell} font-bold text-[#2b4436]`}>Elective Subjects</td>
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                        </tr>
                                    ) : null}
                                    {showCustomHeading ? (
                                        <tr>
                                            <td className={`${cell} font-bold text-[#2b4436]`}>Additional Subjects</td>
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                        </tr>
                                    ) : null}
                                    {showSubgroupHeading ? (
                                        <tr>
                                            <td className={cell}>{grade.subgroup}</td>
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                            <td className={cell} />
                                        </tr>
                                    ) : null}
                                    <tr>
                                        <td className={`${cell} ${grade.subgroup ? 'pl-6 italic' : ''}`}>
                                            {grade.name}
                                        </td>
                                        <td className={`${cell} text-center`}>{grade.term1 ?? ''}</td>
                                        <td className={`${cell} text-center`}>{grade.term2 ?? ''}</td>
                                        <td className={`${cell} text-center`}>{grade.term3 ?? ''}</td>
                                        <td className={`${cell} text-center font-semibold`}>{grade.final ?? ''}</td>
                                        <td className={`${cell} text-center`}>{grade.remarks ?? ''}</td>
                                    </tr>
                                </FragmentRow>
                            );
                        })}
                        <tr className="bg-[#f4f7f3]">
                            <td colSpan={4} className={`${cell} text-right font-bold text-[#2b4436]`}>
                                General Average
                            </td>
                            <td className={`${cell} text-center font-bold text-[#2b4436]`}>{generalAverage ?? ''}</td>
                            <td className={cell} />
                        </tr>
                    </tbody>
                </table>

                <BrandHeading className="mt-4">Performance Descriptors</BrandHeading>
                <table className="mx-auto mt-1.5 w-full max-w-[600px] table-fixed border-collapse text-center text-[10.5px]">
                    <thead>
                        <tr className="text-[#2b4436]">
                            <th className="pb-1 font-bold">Grading Scale</th>
                            <th className="pb-1 font-bold">Description</th>
                            <th className="pb-1 font-bold">Remarks</th>
                        </tr>
                    </thead>
                    <tbody>
                        {DESCRIPTORS.map((descriptor) => (
                            <tr key={descriptor.scale} className="leading-[1.45]">
                                <td>{descriptor.scale}</td>
                                <td className="italic">{descriptor.description}</td>
                                <td className="italic">{descriptor.remarks}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </article>

            {/* Page 2 */}
            <article
                className="report-card-sheet font-sans text-[12px] leading-[1.3] text-[#20251f]"
                aria-label="Klase Learner's Performance Report, page 2"
            >
                <div className="flex items-center justify-between border-b border-[#c3cdc4] pb-2">
                    <p className="font-display text-[15px] font-bold leading-none tracking-[-0.05em] text-[#20251f]">
                        Klase<span className="text-[#466b56]">.</span>
                    </p>
                    <p className="font-mono text-[7px] uppercase tracking-[0.16em] text-[#6c7369]">
                        Learner's Performance Report
                    </p>
                </div>

                <BrandHeading className="mt-4 text-[12px]">Attendance Record</BrandHeading>

                <table className="mt-2 w-full table-fixed border-collapse text-[10px]">
                    <colgroup>
                        <col className="w-[14%]" />
                        {months.map((month) => (
                            <col key={month.month} className="w-[6.5%]" />
                        ))}
                        <col className="w-[14.5%]" />
                    </colgroup>
                    <thead>
                        <tr className="bg-[#e9efe9] text-[#2b4436]">
                            <th className={`${cell} text-center font-bold`}>Month</th>
                            {months.map((month) => (
                                <th key={month.month} className={`${cell} text-center font-normal`}>
                                    {month.month}
                                </th>
                            ))}
                            <th className={`${cell} text-center font-bold`}>Total</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <td className={`${cell} text-center leading-[1.1]`}>
                                No. of Class
                                <br />
                                Days
                            </td>
                            {months.map((month) => (
                                <td key={month.month} className={`${cell} h-[22px] text-center`}>
                                    {month.classDays}
                                </td>
                            ))}
                            <td className={`${cell} text-center`}>
                                {totalOrBlank(sumMonths(months.map((month) => month.classDays)))}
                            </td>
                        </tr>
                        <tr>
                            <td className={`${cell} text-center leading-[1.1]`}>
                                No. of Days
                                <br />
                                Present
                            </td>
                            {months.map((month) => (
                                <td key={month.month} className={`${cell} h-[22px] text-center`}>
                                    {month.daysPresent}
                                </td>
                            ))}
                            <td className={`${cell} text-center`}>
                                {totalOrBlank(sumMonths(months.map((month) => month.daysPresent)))}
                            </td>
                        </tr>
                        <tr>
                            <td className={`${cell} text-center leading-[1.1]`}>
                                No. of Days
                                <br />
                                Absent
                            </td>
                            {months.map((month) => (
                                <td key={month.month} className={`${cell} h-[22px] text-center`}>
                                    {month.daysAbsent}
                                </td>
                            ))}
                            <td className={`${cell} text-center`}>
                                {totalOrBlank(sumMonths(months.map((month) => month.daysAbsent)))}
                            </td>
                        </tr>
                    </tbody>
                </table>

                <BrandHeading className="mt-5 text-[12px]">Teacher's Comments/Remarks</BrandHeading>
                <div className="mt-2 space-y-2">
                    {[
                        { label: 'Term 1', value: form.term1Remarks.trim() },
                        { label: 'Term 2', value: form.term2Remarks.trim() },
                        { label: 'Term 3', value: form.term3Remarks.trim() },
                    ].map((term) => (
                        <div
                            key={term.label}
                            className="min-h-[98px] rounded-[6px] border border-[#c3cdc4] bg-[#f7f9f6] px-2.5 py-2 text-[11px]"
                        >
                            <p className="font-display text-[10.5px] font-bold text-[#2b4436]">{term.label}</p>
                            <p className="mt-1 whitespace-pre-wrap leading-[1.5] text-[#20251f]">
                                {term.value || '\u00A0'}
                            </p>
                        </div>
                    ))}
                </div>

                <BrandHeading className="mt-5 text-[12px]">Parents/Guardian's Signature</BrandHeading>
                <div className="ml-[24%] mt-2.5 max-w-[56%] space-y-2 text-[11px]">
                    {['Term 1', 'Term 2', 'Term 3'].map((term) => (
                        <div key={term} className="flex items-baseline gap-1">
                            <span className="w-[42px] shrink-0 text-[#3b423a]">{term}</span>
                            <span className="min-w-0 flex-1 border-b border-[#9aa79b] leading-[1.3]">&nbsp;</span>
                        </div>
                    ))}
                </div>

                <BrandHeading className="mt-5 text-[12px]">Certificate of Transfer</BrandHeading>
                <div className="mt-2 text-[11px] leading-[1.5] text-[#20251f]">
                    <p className="text-justify">
                        This is to certify that the above-named learner has satisfactorily completed the requirements
                        for the grade level indicated.
                    </p>
                    <div className="mt-2 flex items-baseline gap-1">
                        <span className="shrink-0">Admitted to Grade:</span>
                        <span className="w-[42%] border-b border-[#9aa79b] leading-[1.3]">&nbsp;</span>
                    </div>
                    <div className="mt-1 flex items-baseline gap-1">
                        <span className="shrink-0">Eligible for Admission to Grade:</span>
                        <span className="w-[30%] border-b border-[#9aa79b] leading-[1.3]">&nbsp;</span>
                    </div>

                    <div className="mt-2.5 grid grid-cols-2 gap-x-10">
                        <div>
                            <p className="font-bold text-[#2b4436]">Approved:</p>
                            <div className="mt-8 w-[62%] border-t border-[#9aa79b] pt-0.5 text-center text-[9.5px]">
                                School Head
                            </div>
                        </div>
                        <div className="text-center">
                            <p className="mt-9 border-b border-[#9aa79b] pb-0.5 text-[10.5px] font-bold tracking-[0.02em]">
                                {adviser || '\u00A0'}
                            </p>
                            <p className="mt-0.5 text-[10px] italic">Adviser</p>
                        </div>
                    </div>
                </div>

                <BrandHeading className="mt-5 text-[12px]">Cancellation of Eligibility to Transfer</BrandHeading>
                <div className="mt-2 text-[11px]">
                    <div className="flex items-baseline justify-between gap-4">
                        <div className="flex flex-1 items-baseline gap-1">
                            <span className="shrink-0">Admitted in:</span>
                            <span className="min-w-0 flex-1 border-b border-[#9aa79b] leading-[1.3]">&nbsp;</span>
                        </div>
                        <div className="flex w-[38%] items-baseline gap-1">
                            <span className="shrink-0">Date:</span>
                            <span className="min-w-0 flex-1 border-b border-[#9aa79b] leading-[1.3]">&nbsp;</span>
                        </div>
                    </div>
                    <div className="mt-7 w-[32%] border-t border-[#9aa79b] pt-0.5 text-center text-[10.5px]">
                        School Head
                    </div>
                </div>
            </article>
        </>
    );
}

function FragmentRow({ children }: { children: ReactNode }) {
    return <>{children}</>;
}

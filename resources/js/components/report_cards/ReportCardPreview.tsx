import { useEffect, useRef, useState } from 'react';
import type { CSSProperties, ReactNode } from 'react';

import { averageOf, finalGrade, gradeRemarks, subjectDisplayName, toNumber } from './helpers';
import { KlaseReportCard } from './KlaseReportCard';
import type { LearningArea, ReportCardClassroom, ReportCardFormData } from './types';

const SHEET_WIDTH = 794;

const DESCRIPTORS = [
    { scale: '90-100', description: 'Advancing', remarks: 'Passed' },
    { scale: '80-89', description: 'Benchmarking', remarks: 'Passed' },
    { scale: '75-79', description: 'Connecting', remarks: 'Passed' },
    { scale: '65-74', description: 'Developing', remarks: 'Failed' },
    { scale: '0-64', description: 'Emerging', remarks: 'Failed' },
];

const cell = 'border border-[#2b2b2b] px-1.5 py-[4px] align-middle leading-[1.2]';

function Line({ value, className = '' }: { value?: string; className?: string }) {
    return (
        <span className={`block min-w-0 flex-1 border-b border-[#2b2b2b] px-1 leading-[1.3] ${className}`}>
            {value || '\u00A0'}
        </span>
    );
}

function PreviewHeading({ children, className = '' }: { children: ReactNode; className?: string }) {
    return (
        <h3 className={`text-center text-[12.5px] font-bold uppercase leading-tight tracking-[0.05em] ${className}`}>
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

function DepEdSeal() {
    return (
        <div className="flex size-[68px] shrink-0 items-center justify-center rounded-full border-[3px] border-[#1d3f7a] bg-[#f6f2e3]">
            <div className="flex size-[52px] flex-col items-center justify-center rounded-full border border-[#b08a2e] text-center leading-none">
                <span className="text-[7.5px] font-bold tracking-[0.04em] text-[#1d3f7a]">DEPED</span>
                <span className="my-[2px] text-[7px] text-[#b08a2e]">★</span>
                <span className="text-[6px] text-[#1d3f7a]">PH</span>
            </div>
        </div>
    );
}

interface ReportCardPreviewProps {
    classroom: ReportCardClassroom;
    studentName: string;
    teacherName: string;
    learningAreas: LearningArea[];
    form: ReportCardFormData;
}

export function ReportCardPreview({
    classroom,
    studentName,
    teacherName,
    learningAreas,
    form,
}: ReportCardPreviewProps) {
    const containerRef = useRef<HTMLDivElement>(null);
    const [zoom, setZoom] = useState(1);

    useEffect(() => {
        const element = containerRef.current;
        if (!element) return;

        function update() {
            const width = element?.clientWidth ?? 0;
            if (width <= 0) return;
            setZoom(Math.min(1, Math.max(0.3, Math.floor((width / SHEET_WIDTH) * 100) / 100)));
        }

        update();
        const observer = new ResizeObserver(update);
        observer.observe(element);
        return () => observer.disconnect();
    }, []);

    const grades = learningAreas
        .filter((area) => !form.removedSubjects.includes(area.key))
        .map((area) => {
            const row = form.grades.find((grade) => grade.area === area.key);
            const term1 = toNumber(row?.term1 ?? '');
            const term2 = toNumber(row?.term2 ?? '');
            const term3 = toNumber(row?.term3 ?? '');
            const final = finalGrade(term1, term2, term3);

            return {
                area,
                name: subjectDisplayName(area, form.subjectNames),
                term1,
                term2,
                term3,
                final,
                remarks: gradeRemarks(final),
            };
        });
    const generalAverage = averageOf(grades.map((grade) => grade.final));

    const region = form.region.trim() || 'Region I';
    const division = form.division.trim();
    const district = form.district.trim();
    const municipality = form.municipality.trim() || 'Municipality/City, Province';
    const schoolName = form.schoolName.trim();
    const adviser = teacherName.trim().toUpperCase();
    const months = form.attendance.months;

    return (
        <div ref={containerRef} className="w-full print:block">
            <div className="flex justify-center print:block">
                <div className="report-card-sheets" style={{ '--report-card-zoom': zoom } as CSSProperties}>
                    {form.template === 'klase' ? (
                        <KlaseReportCard
                            classroom={classroom}
                            studentName={studentName}
                            teacherName={teacherName}
                            learningAreas={learningAreas}
                            form={form}
                        />
                    ) : (
                        <>
                            {/* Page 1 */}
                            <article
                                className="report-card-sheet deped-sheet"
                                aria-label="Learner's Performance Report, page 1"
                            >
                                <header className="grid grid-cols-[68px_minmax(0,1fr)_68px] items-center gap-2">
                                    <DepEdSeal />
                                    <div className="text-center text-[11px] leading-[1.3]">
                                        <p>Republic of the Philippines</p>
                                        <p>Department of Education</p>
                                        <p>{region}</p>
                                        <div className="mx-auto flex w-full max-w-[420px] items-baseline justify-center gap-1">
                                            <span className="shrink-0 text-[11.5px] font-bold tracking-[0.01em]">
                                                SCHOOLS DIVISION OFFICE OF
                                            </span>
                                            <span className="min-w-0 flex-1 border-b border-[#2b2b2b] px-1 text-center leading-[1.2]">
                                                {division || '\u00A0'}
                                            </span>
                                        </div>
                                        <div className="flex items-baseline justify-center gap-1">
                                            <span>District</span>
                                            <span className="inline-block w-[96px] border-b border-[#2b2b2b] px-1 text-center leading-[1.2]">
                                                {district || '\u00A0'}
                                            </span>
                                        </div>
                                        <p>{municipality}</p>
                                    </div>
                                    <div className="flex size-[68px] shrink-0 items-center justify-center rounded-full border border-[#2b2b2b] text-center text-[8px] leading-[1.2]">
                                        School
                                        <br />
                                        logo
                                    </div>
                                </header>

                                <div className="mx-auto mt-2.5 flex w-full max-w-[520px] items-baseline gap-1 text-[11.5px]">
                                    <span className="shrink-0">School:</span>
                                    <Line value={schoolName} />
                                </div>

                                <div className="mt-3 text-center">
                                    <h1 className="text-[17px] font-bold leading-tight tracking-[0.035em]">
                                        LEARNER'S PERFORMANCE REPORT
                                    </h1>
                                    <p className="mt-1 text-[12px]">School Year {classroom.schoolYear}</p>
                                </div>

                                <div className="mt-3.5 space-y-1.5 text-[11px]">
                                    <div className="grid grid-cols-12 gap-x-3">
                                        <div className="col-span-6 flex items-baseline gap-1">
                                            <span className="shrink-0">Name:</span>
                                            <Line value={studentName} />
                                        </div>
                                        <div className="col-span-2 flex items-baseline gap-1">
                                            <span className="shrink-0">Age:</span>
                                            <Line value={form.age.trim()} />
                                        </div>
                                        <div className="col-span-4 flex items-baseline gap-1">
                                            <span className="shrink-0">Sex:</span>
                                            <Line value={form.sex.trim()} />
                                        </div>
                                    </div>
                                    <div className="grid grid-cols-12 gap-x-3">
                                        <div className="col-span-6 flex items-baseline gap-1">
                                            <span className="shrink-0">LRN:</span>
                                            <Line value={form.lrn.trim()} />
                                        </div>
                                        <div className="col-span-2 flex items-baseline gap-1">
                                            <span className="shrink-0">Grade:</span>
                                            <Line value={form.gradeLevel.trim()} />
                                        </div>
                                        <div className="col-span-4 flex items-baseline gap-1">
                                            <span className="shrink-0">Section:</span>
                                            <Line value={classroom.section} />
                                        </div>
                                    </div>
                                    <div className="grid grid-cols-12 gap-x-3">
                                        <div className="col-span-6 flex items-baseline gap-1">
                                            <span className="shrink-0">Track (SHS only)</span>
                                            <Line value={form.track.trim()} />
                                        </div>
                                    </div>
                                </div>

                                <div className="mt-4 text-[11.5px] leading-[1.55]">
                                    <p>Dear Parents,</p>
                                    <p className="indent-8 text-justify">
                                        This Performance Report shows the ability and progress your child has made in
                                        the different learning areas as well as his/her core values.
                                    </p>
                                    <p className="indent-8 text-justify">
                                        The school welcomes you should you desire to know more about your child's
                                        progress.
                                    </p>
                                </div>

                                <PreviewHeading className="mt-4">Learning Progress and Achievement</PreviewHeading>

                                <table className="mt-1.5 w-full table-fixed border-collapse text-[11px]">
                                    <colgroup>
                                        <col className="w-[42%]" />
                                        <col className="w-[8.5%]" />
                                        <col className="w-[8.5%]" />
                                        <col className="w-[8.5%]" />
                                        <col className="w-[15%]" />
                                        <col className="w-[17.5%]" />
                                    </colgroup>
                                    <thead>
                                        <tr>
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
                                        <tr>
                                            <th className={`${cell} text-center font-bold`}>1</th>
                                            <th className={`${cell} text-center font-bold`}>2</th>
                                            <th className={`${cell} text-center font-bold`}>3</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {grades.map((grade, index) => {
                                            const previous = grades[index - 1];
                                            const showElectiveHeading =
                                                grade.area.group === 'elective' && previous?.area.group !== 'elective';
                                            const showSubgroupHeading =
                                                grade.area.subgroup !== null &&
                                                previous?.area.subgroup !== grade.area.subgroup;

                                            return (
                                                <FragmentRow key={grade.area.key}>
                                                    {index === 0 && grade.area.group === 'core' ? (
                                                        <tr>
                                                            <td className={`${cell} font-bold`}>Core Subjects</td>
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                        </tr>
                                                    ) : null}
                                                    {showElectiveHeading ? (
                                                        <tr>
                                                            <td className={`${cell} font-bold`}>Elective Subjects</td>
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                        </tr>
                                                    ) : null}
                                                    {showSubgroupHeading ? (
                                                        <tr>
                                                            <td className={cell}>{grade.area.subgroup}</td>
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                            <td className={cell} />
                                                        </tr>
                                                    ) : null}
                                                    <tr>
                                                        <td
                                                            className={`${cell} ${grade.area.subgroup ? 'pl-6 italic' : ''}`}
                                                        >
                                                            {grade.name}
                                                        </td>
                                                        <td className={`${cell} text-center`}>{grade.term1 ?? ''}</td>
                                                        <td className={`${cell} text-center`}>{grade.term2 ?? ''}</td>
                                                        <td className={`${cell} text-center`}>{grade.term3 ?? ''}</td>
                                                        <td className={`${cell} text-center`}>{grade.final ?? ''}</td>
                                                        <td className={`${cell} text-center`}>{grade.remarks ?? ''}</td>
                                                    </tr>
                                                </FragmentRow>
                                            );
                                        })}
                                        <tr>
                                            <td colSpan={4} className={`${cell} text-right font-bold`}>
                                                General Average
                                            </td>
                                            <td className={`${cell} text-center font-bold`}>{generalAverage ?? ''}</td>
                                            <td className={cell} />
                                        </tr>
                                    </tbody>
                                </table>

                                <PreviewHeading className="mt-5">Performance Descriptors</PreviewHeading>
                                <table className="mx-auto mt-1.5 w-full max-w-[600px] table-fixed border-collapse text-center text-[11px]">
                                    <thead>
                                        <tr>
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
                                className="report-card-sheet deped-sheet"
                                aria-label="Learner's Performance Report, page 2"
                            >
                                <PreviewHeading className="text-[13px]">Attendance Record</PreviewHeading>

                                <table className="mt-2 w-full table-fixed border-collapse text-[10.5px]">
                                    <colgroup>
                                        <col className="w-[14%]" />
                                        {months.map((month) => (
                                            <col key={month.month} className="w-[6.5%]" />
                                        ))}
                                        <col className="w-[14.5%]" />
                                    </colgroup>
                                    <thead>
                                        <tr className="bg-[#ececec]">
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

                                <PreviewHeading className="mt-6">Teacher's Comments/Remarks</PreviewHeading>
                                <div className="mt-2.5 space-y-2.5">
                                    {[
                                        { label: 'Term 1', value: form.term1Remarks.trim() },
                                        { label: 'Term 2', value: form.term2Remarks.trim() },
                                        { label: 'Term 3', value: form.term3Remarks.trim() },
                                    ].map((term) => (
                                        <div
                                            key={term.label}
                                            className="min-h-[106px] border border-[#2b2b2b] px-2.5 py-2 text-[11.5px]"
                                        >
                                            <p className="font-bold leading-tight">{term.label}</p>
                                            <p className="mt-1.5 whitespace-pre-wrap leading-[1.5]">
                                                {term.value || '\u00A0'}
                                            </p>
                                        </div>
                                    ))}
                                </div>

                                <PreviewHeading className="mt-6">Parents/Guardian's Signature</PreviewHeading>
                                <div className="ml-[24%] mt-3 max-w-[56%] space-y-2.5 text-[11.5px]">
                                    {['Term 1', 'Term 2', 'Term 3'].map((term) => (
                                        <div key={term} className="flex items-baseline gap-1">
                                            <span className="w-[42px] shrink-0">{term}</span>
                                            <span className="min-w-0 flex-1 border-b border-[#2b2b2b] leading-[1.3]">
                                                &nbsp;
                                            </span>
                                        </div>
                                    ))}
                                </div>

                                <PreviewHeading className="mt-6">Certificate of Transfer</PreviewHeading>
                                <div className="mt-2.5 text-[11.5px] leading-[1.5]">
                                    <p className="text-justify">
                                        This is to certify that the above-named learner has satisfactorily completed the
                                        requirements for the grade level indicated.
                                    </p>
                                    <div className="mt-2 flex items-baseline gap-1">
                                        <span className="shrink-0">Admitted to Grade:</span>
                                        <span className="w-[42%] border-b border-[#2b2b2b] leading-[1.3]">&nbsp;</span>
                                    </div>
                                    <div className="mt-1 flex items-baseline gap-1">
                                        <span className="shrink-0">Eligible for Admission to Grade:</span>
                                        <span className="w-[30%] border-b border-[#2b2b2b] leading-[1.3]">&nbsp;</span>
                                    </div>

                                    <div className="mt-2.5 grid grid-cols-2 gap-x-10">
                                        <div>
                                            <p className="font-bold">Approved:</p>
                                            <div className="mt-9 w-[62%] border-t border-[#2b2b2b] pt-0.5 text-center text-[9.5px]">
                                                School Head
                                            </div>
                                        </div>
                                        <div className="text-center">
                                            <p className="mt-10 border-b border-[#2b2b2b] pb-0.5 text-[10.5px] font-bold tracking-[0.02em]">
                                                {adviser || '\u00A0'}
                                            </p>
                                            <p className="mt-0.5 text-[10px] italic">Adviser</p>
                                        </div>
                                    </div>
                                </div>

                                <PreviewHeading className="mt-6">
                                    Cancellation of Eligibility to Transfer
                                </PreviewHeading>
                                <div className="mt-2.5 text-[11.5px]">
                                    <div className="flex items-baseline justify-between gap-4">
                                        <div className="flex flex-1 items-baseline gap-1">
                                            <span className="shrink-0">Admitted in:</span>
                                            <span className="min-w-0 flex-1 border-b border-[#2b2b2b] leading-[1.3]">
                                                &nbsp;
                                            </span>
                                        </div>
                                        <div className="flex w-[38%] items-baseline gap-1">
                                            <span className="shrink-0">Date:</span>
                                            <span className="min-w-0 flex-1 border-b border-[#2b2b2b] leading-[1.3]">
                                                &nbsp;
                                            </span>
                                        </div>
                                    </div>
                                    <div className="mt-8 w-[32%] border-t border-[#2b2b2b] pt-0.5 text-center text-[10.5px]">
                                        School Head
                                    </div>
                                </div>
                            </article>
                        </>
                    )}
                </div>
            </div>
        </div>
    );
}

function FragmentRow({ children }: { children: ReactNode }) {
    return <>{children}</>;
}

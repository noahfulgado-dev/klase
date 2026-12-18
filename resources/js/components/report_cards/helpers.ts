import type {
    AttendanceMonthData,
    LearningArea,
    ReportCardData,
    ReportCardFormAttendanceMonth,
    ReportCardFormData,
    ReportCardFormGrade,
} from './types';

export function toNumber(value: string): number | null {
    const trimmed = value.trim();
    if (trimmed === '') return null;

    const parsed = Number(trimmed);

    return Number.isFinite(parsed) ? parsed : null;
}

export function finalGrade(term1: number | null, term2: number | null, term3: number | null): number | null {
    if (term1 === null || term2 === null || term3 === null) return null;

    return Math.round((term1 + term2 + term3) / 3);
}

export function gradeRemarks(final: number | null): string | null {
    if (final === null) return null;

    return final >= 75 ? 'Passed' : 'Failed';
}

export function averageOf(values: (number | null)[]): number | null {
    const present = values.filter((value): value is number => value !== null);
    if (present.length === 0) return null;

    return Math.round(present.reduce((sum, value) => sum + value, 0) / present.length);
}

export function subjectDisplayName(area: LearningArea, subjectNames: Record<string, string>): string {
    const override = subjectNames[area.key]?.trim();

    return override ? override : area.name;
}

export function subjectValidationError(form: ReportCardFormData, learningAreas: LearningArea[]): string | null {
    const used = new Set<string>();

    for (const area of learningAreas) {
        if (form.removedSubjects.includes(area.key)) continue;

        const override = form.subjectNames[area.key]?.trim() ?? '';
        const name = override ? override : area.name;

        if (name.length > 100) return 'Subject names must be 100 characters or fewer.';

        const lowered = name.toLowerCase();

        if (override && override.toLowerCase() !== area.name.toLowerCase()) {
            const reusesDefault = learningAreas.some(
                (other) => other.key.toLowerCase() === lowered || other.name.toLowerCase() === lowered,
            );

            if (reusesDefault) return 'Subject names cannot reuse a default learning area name.';
        }

        if (used.has(lowered)) return 'Subject names must be unique.';
        used.add(lowered);
    }

    if (form.template !== 'klase') return null;

    for (const subject of form.subjects) {
        const name = subject.trim();

        if (!name) return 'Enter a subject name.';
        if (name.length > 100) return 'Subject names must be 100 characters or fewer.';

        const lowered = name.toLowerCase();

        if (learningAreas.some((area) => area.key.toLowerCase() === lowered || area.name.toLowerCase() === lowered)) {
            return 'Subject names cannot reuse a default learning area name.';
        }

        if (used.has(lowered)) return 'A subject with this name already exists.';
        used.add(lowered);
    }

    return null;
}

function textOrBlank(value: string | null | undefined): string {
    return value ?? '';
}

function numberOrBlank(value: number | null | undefined): string {
    return value !== null && value !== undefined ? String(value) : '';
}

export function buildFormGrade(area: string, grade: ReportCardData['grades'][number] | undefined): ReportCardFormGrade {
    return {
        area,
        term1: numberOrBlank(grade?.term1),
        term2: numberOrBlank(grade?.term2),
        term3: numberOrBlank(grade?.term3),
    };
}

function buildFormAttendanceMonth(
    month: string,
    entry: AttendanceMonthData | undefined,
): ReportCardFormAttendanceMonth {
    return {
        month,
        classDays: numberOrBlank(entry?.classDays),
        daysPresent: numberOrBlank(entry?.daysPresent),
        daysAbsent: numberOrBlank(entry?.daysAbsent),
    };
}

export function buildReportCardFormData(
    reportCard: ReportCardData | null,
    learningAreas: LearningArea[],
    attendanceMonths: string[],
): ReportCardFormData {
    const customSubjects: string[] = [];
    for (const subject of reportCard?.subjects ?? []) {
        const name = subject.trim();
        if (!name) continue;
        if (learningAreas.some((area) => area.key === name || area.name.toLowerCase() === name.toLowerCase())) {
            continue;
        }
        if (customSubjects.some((existing) => existing.toLowerCase() === name.toLowerCase())) continue;
        customSubjects.push(name);
    }

    return {
        lrn: textOrBlank(reportCard?.lrn),
        age: numberOrBlank(reportCard?.age),
        sex: textOrBlank(reportCard?.sex),
        gradeLevel: textOrBlank(reportCard?.gradeLevel),
        track: textOrBlank(reportCard?.track),
        region: textOrBlank(reportCard?.region),
        division: textOrBlank(reportCard?.division),
        district: textOrBlank(reportCard?.district),
        municipality: textOrBlank(reportCard?.municipality),
        schoolName: textOrBlank(reportCard?.schoolName),
        template: reportCard?.template ?? 'deped',
        subjects: customSubjects,
        removedSubjects: (reportCard?.removedSubjects ?? []).filter((key) =>
            learningAreas.some((area) => area.key === key),
        ),
        subjectNames: { ...reportCard?.subjectNames },
        term1Remarks: textOrBlank(reportCard?.term1Remarks),
        term2Remarks: textOrBlank(reportCard?.term2Remarks),
        term3Remarks: textOrBlank(reportCard?.term3Remarks),
        attendance: {
            months: attendanceMonths.map((month) =>
                buildFormAttendanceMonth(
                    month,
                    reportCard?.attendance.months.find((entry) => entry.month === month),
                ),
            ),
        },
        grades: [
            ...learningAreas.map((area) =>
                buildFormGrade(
                    area.key,
                    reportCard?.grades.find((grade) => grade.area === area.key),
                ),
            ),
            ...customSubjects.map((subject) =>
                buildFormGrade(
                    subject,
                    reportCard?.grades.find((grade) => grade.area === subject),
                ),
            ),
        ],
    };
}

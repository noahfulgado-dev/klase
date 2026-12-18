export type LearningAreaGroup = 'core' | 'elective';

export type ReportCardTemplate = 'deped' | 'klase';

export interface LearningArea {
    key: string;
    name: string;
    group: LearningAreaGroup;
    subgroup: string | null;
}

export interface AttendanceMonthData {
    month: string;
    classDays: number | null;
    daysPresent: number | null;
    daysAbsent: number | null;
}

export interface ReportCardGradeData {
    area: string;
    term1: number | null;
    term2: number | null;
    term3: number | null;
    finalGrade: number | null;
    remarks: string | null;
}

export interface ReportCardData {
    lrn: string | null;
    age: number | null;
    sex: string | null;
    gradeLevel: string | null;
    track: string | null;
    region: string | null;
    division: string | null;
    district: string | null;
    municipality: string | null;
    schoolName: string | null;
    template: ReportCardTemplate;
    subjects: string[];
    removedSubjects: string[];
    subjectNames: Record<string, string>;
    term1Remarks: string | null;
    term2Remarks: string | null;
    term3Remarks: string | null;
    attendance: { months: AttendanceMonthData[] };
    grades: ReportCardGradeData[];
    generalAverage: number | null;
}

export interface ReportCardClassroom {
    id: number;
    name: string;
    section: string;
    schoolYear: string;
    studentsCount: number;
}

export interface ReportCardStudent {
    id: number;
    name: string;
}

export interface ReportCardFormGrade {
    area: string;
    term1: string;
    term2: string;
    term3: string;
}

export interface ReportCardFormAttendanceMonth {
    month: string;
    classDays: string;
    daysPresent: string;
    daysAbsent: string;
}

export interface ReportCardFormData {
    lrn: string;
    age: string;
    sex: string;
    gradeLevel: string;
    track: string;
    region: string;
    division: string;
    district: string;
    municipality: string;
    schoolName: string;
    template: ReportCardTemplate;
    subjects: string[];
    removedSubjects: string[];
    subjectNames: Record<string, string>;
    term1Remarks: string;
    term2Remarks: string;
    term3Remarks: string;
    attendance: { months: ReportCardFormAttendanceMonth[] };
    grades: ReportCardFormGrade[];
}

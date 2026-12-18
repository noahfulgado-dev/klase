export interface DashboardStats {
    students: number;
    classes: number;
    pending: number;
    average: number | null;
    averageDelta: number | null;
}

export interface ClassroomSummary {
    id: number;
    name: string;
    section: string;
    schoolYear: string;
    studentsCount: number;
    pending: number;
    average: number | null;
}

export interface GradingSystem {
    writtenWork: number;
    performanceTask: number;
    quarterlyExam: number;
}

export interface GradeRow {
    id: number;
    name: string;
    writtenWork: number | null;
    performanceTask: number | null;
    quarterlyExam: number | null;
    finalGrade: number | null;
    descriptor: string | null;
    missing: number;
}

export interface Encoding {
    quarter: number;
    completed: number;
    total: number;
    percent: number;
}

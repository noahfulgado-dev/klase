use std::collections::HashMap;

use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Student;

pub const ATTENDANCE_MONTHS: [&str; 11] = [
    "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec", "Jan", "Feb", "Mar", "Apr",
];

pub const REPORT_CARD_TEMPLATE_DEPED: &str = "deped";
pub const REPORT_CARD_TEMPLATE_KLASE: &str = "klase";
pub const REPORT_CARD_TEMPLATES: [&str; 2] = [REPORT_CARD_TEMPLATE_DEPED, REPORT_CARD_TEMPLATE_KLASE];

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LearningAreaGroup {
    Core,
    Elective,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LearningArea {
    pub key: &'static str,
    pub name: &'static str,
    pub group: LearningAreaGroup,
    pub subgroup: Option<&'static str>,
}

pub const LEARNING_AREAS: [LearningArea; 9] = [
    LearningArea {
        key: "effective_communication",
        name: "Effective Communication",
        group: LearningAreaGroup::Core,
        subgroup: Some("Effective Communication/ Mabisang Komunikasyon"),
    },
    LearningArea {
        key: "mabisang_komunikasyon",
        name: "Mabisang Komunikasyon",
        group: LearningAreaGroup::Core,
        subgroup: Some("Effective Communication/ Mabisang Komunikasyon"),
    },
    LearningArea {
        key: "general_mathematics",
        name: "General Mathematics",
        group: LearningAreaGroup::Core,
        subgroup: None,
    },
    LearningArea {
        key: "general_science",
        name: "General Science",
        group: LearningAreaGroup::Core,
        subgroup: None,
    },
    LearningArea {
        key: "life_and_career_skills",
        name: "Life and Career Skills",
        group: LearningAreaGroup::Core,
        subgroup: None,
    },
    LearningArea {
        key: "kasaysayan_at_lipunan",
        name: "Pag-aaral ng Kasaysayan at Lipunan ng Pilipino",
        group: LearningAreaGroup::Core,
        subgroup: None,
    },
    LearningArea {
        key: "academic_elective_1",
        name: "Academic Elective 1",
        group: LearningAreaGroup::Elective,
        subgroup: None,
    },
    LearningArea {
        key: "academic_elective_2",
        name: "Academic Elective 2",
        group: LearningAreaGroup::Elective,
        subgroup: None,
    },
    LearningArea {
        key: "academic_elective_3",
        name: "Academic Elective 3",
        group: LearningAreaGroup::Elective,
        subgroup: None,
    },
];

#[laravel::input]
#[derive(Clone, Debug, Default, PartialEq, Serialize, db::Json)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceMonth {
    #[validate(max_length(10))]
    pub month: String,
    #[validate(between(0, 366))]
    pub class_days: Option<i64>,
    #[validate(between(0, 366))]
    pub days_present: Option<i64>,
    #[validate(between(0, 366))]
    pub days_absent: Option<i64>,
}

#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize, db::Json)]
#[serde(rename_all = "camelCase")]
pub struct Attendance {
    #[validate(max_items(11))]
    pub months: Vec<AttendanceMonth>,
}

impl Attendance {
    pub fn blank() -> Self {
        Self {
            months: ATTENDANCE_MONTHS
                .iter()
                .map(|month| AttendanceMonth {
                    month: (*month).to_string(),
                    ..Default::default()
                })
                .collect(),
        }
    }
}

#[model]
pub struct ReportCard {
    pub id: u64,
    pub student_id: u64,
    pub lrn: Option<String>,
    pub age: Option<i64>,
    pub sex: Option<String>,
    pub grade_level: Option<String>,
    pub track: Option<String>,
    pub region: Option<String>,
    pub division: Option<String>,
    pub district: Option<String>,
    pub municipality: Option<String>,
    pub school_name: Option<String>,
    #[default]
    pub template: String,
    #[default]
    pub subjects: db::Json<Vec<String>>,
    #[default]
    pub removed_subjects: db::Json<Vec<String>>,
    #[default]
    pub subject_names: db::Json<HashMap<String, String>>,
    pub term_1_remarks: Option<String>,
    pub term_2_remarks: Option<String>,
    pub term_3_remarks: Option<String>,
    pub attendance: Attendance,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub student: BelongsTo<Student>,
}

#[model]
pub struct ReportCardGrade {
    pub id: u64,
    pub report_card_id: u64,
    pub learning_area: String,
    pub term_1: Option<i64>,
    pub term_2: Option<i64>,
    pub term_3: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub report_card: BelongsTo<ReportCard>,
}

impl ReportCardGrade {
    pub fn final_grade(&self) -> Option<i64> {
        let terms = [self.term_1?, self.term_2?, self.term_3?];
        let average = terms.iter().sum::<i64>() as f64 / terms.len() as f64;

        Some(average.round() as i64)
    }

    pub fn remarks(&self) -> Option<&'static str> {
        self.final_grade()
            .map(|grade| if grade >= 75 { "Passed" } else { "Failed" })
    }
}

#[factory(ReportCard)]
pub struct ReportCardFactory;

impl ReportCardFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ReportCard> {
        let attendance = Attendance::blank();

        create!(ReportCard {
            student: Student::factory(),
            attendance,
        })
    }
}

#[factory(ReportCardGrade)]
pub struct ReportCardGradeFactory;

impl ReportCardGradeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ReportCardGrade> {
        create!(ReportCardGrade {
            report_card: ReportCard::factory(),
            learning_area: "general_mathematics",
            term_1: Some(90),
            term_2: Some(90),
            term_3: Some(90),
        })
    }
}

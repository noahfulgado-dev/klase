use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::{Classroom, GradingSystem, Student, User, descriptor};
use crate::support::pdf::{Font, PdfDocument, fit_text, text_width};

const MARGIN: f64 = 36.0;
const CONTENT_RIGHT: f64 = 806.0;
const ROW_HEIGHT: f64 = 20.0;
const HEADER_HEIGHT: f64 = 30.0;
const FIRST_TABLE_TOP: f64 = 422.0;
const NEXT_TABLE_TOP: f64 = 510.0;
const FIRST_PAGE_ROWS: usize = 18;
const NEXT_PAGE_ROWS: usize = 21;

const INDEX_CENTER: f64 = 51.0;
const NAME_LEFT: f64 = 72.0;
const NAME_MAX_WIDTH: f64 = 178.0;
const WRITTEN_RIGHT: f64 = 340.0;
const PERFORMANCE_RIGHT: f64 = 430.0;
const EXAM_RIGHT: f64 = 520.0;
const FINAL_RIGHT: f64 = 590.0;
const DESCRIPTOR_LEFT: f64 = 602.0;
const DESCRIPTOR_MAX_WIDTH: f64 = 198.0;

const QUARTER_NAMES: [&str; 4] = ["First", "Second", "Third", "Fourth"];

const COLOR_INK: (f64, f64, f64) = (0.125, 0.145, 0.122);
const COLOR_ACCENT: (f64, f64, f64) = (0.275, 0.420, 0.337);
const COLOR_MUTED: (f64, f64, f64) = (0.424, 0.451, 0.412);
const COLOR_LINE: (f64, f64, f64) = (0.824, 0.843, 0.796);

#[laravel::query]
pub struct GradebookExportQuery {
    #[default = 2]
    #[validate(between(1, 4))]
    quarter: i64,
}

struct GradebookEntry {
    name: String,
    written_work: Option<i64>,
    performance_task: Option<i64>,
    quarterly_exam: Option<i64>,
    final_grade: Option<i64>,
    descriptor: Option<&'static str>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    classroom: Classroom,
    Query(query): Query<GradebookExportQuery>,
) -> laravel::Result<Response> {
    if classroom.user_id != user.id {
        return Err(laravel::abort(404));
    }

    let classroom = Classroom::query()
        .filter(Classroom::id.eq(classroom.id))
        .with(Classroom::students.with(Student::grades))
        .first_or_fail()
        .await?;

    let quarter = query.quarter;
    let weights = GradingSystem::from_classroom(&classroom);
    let mut students: Vec<&Student> = classroom.students.iter().collect();
    students.sort_by_key(|student| student.id);

    let entries: Vec<GradebookEntry> = students
        .into_iter()
        .map(|student| {
            let grade = student.grades.iter().find(|grade| grade.quarter == quarter);
            let final_grade = grade.and_then(|grade| grade.final_grade(weights));

            GradebookEntry {
                name: student.name.clone(),
                written_work: grade.and_then(|grade| grade.written_work),
                performance_task: grade.and_then(|grade| grade.performance_task),
                quarterly_exam: grade.and_then(|grade| grade.quarterly_exam),
                final_grade,
                descriptor: final_grade.map(descriptor),
            }
        })
        .collect();

    let mut pages: Vec<&[GradebookEntry]> = Vec::new();
    if entries.is_empty() {
        pages.push(&[]);
    } else {
        let first = entries.len().min(FIRST_PAGE_ROWS);
        pages.push(&entries[..first]);

        let mut start = first;
        while start < entries.len() {
            let end = (start + NEXT_PAGE_ROWS).min(entries.len());
            pages.push(&entries[start..end]);
            start = end;
        }
    }

    let mut document = PdfDocument::new();
    let page_count = pages.len();

    for (page_index, page_entries) in pages.iter().enumerate() {
        document.new_page();

        let table_top = if page_index == 0 {
            draw_first_page_header(&mut document, &classroom, quarter, &weights, &entries);
            FIRST_TABLE_TOP
        } else {
            draw_continuation_header(&mut document, &classroom);
            NEXT_TABLE_TOP
        };

        draw_table_header(&mut document, table_top, weights);

        if page_entries.is_empty() {
            document.text_center(
                (MARGIN + CONTENT_RIGHT) / 2.0,
                table_top - HEADER_HEIGHT - 30.0,
                9.0,
                Font::Regular,
                0.5,
                "No students in this class yet.",
            );
        }

        let mut row_top = table_top - HEADER_HEIGHT;

        for (row_index, entry) in page_entries.iter().enumerate() {
            let number = if page_index == 0 {
                row_index + 1
            } else {
                FIRST_PAGE_ROWS + (page_index - 1) * NEXT_PAGE_ROWS + row_index + 1
            };

            draw_row(&mut document, row_top, number, entry);
            row_top -= ROW_HEIGHT;
        }

        draw_footer(&mut document, &user, page_index + 1, page_count);
    }

    let subject = slug(&format!("{} {}", classroom.name, classroom.section));
    let subject = if subject.is_empty() {
        "class".to_string()
    } else {
        subject
    };
    let filename = format!("gradebook-{subject}-q{quarter}.pdf");

    Ok(Response::new(document.into_bytes())
        .with_header("content-type", "application/pdf")
        .with_header("content-disposition", format!("inline; filename=\"{filename}\"")))
}

fn draw_first_page_header(
    document: &mut PdfDocument,
    classroom: &Classroom,
    quarter: i64,
    weights: &GradingSystem,
    entries: &[GradebookEntry],
) {
    document.text(MARGIN, 556.0, 7.5, Font::Bold, 0.45, "CLASS RECORD");
    draw_logo(document, CONTENT_RIGHT, 532.0, 18.0, true);
    document.text(
        MARGIN,
        532.0,
        18.0,
        Font::Bold,
        0.12,
        &fit_text(
            &format!("{} - {}", classroom.name, classroom.section),
            CONTENT_RIGHT - MARGIN,
            18.0,
        ),
    );
    document.text(
        MARGIN,
        513.0,
        9.5,
        Font::Regular,
        0.4,
        &format!(
            "S.Y. {}  |  {} Quarter",
            classroom.school_year,
            QUARTER_NAMES[(quarter - 1) as usize]
        ),
    );
    document.line(MARGIN, 501.0, CONTENT_RIGHT, 501.0, 0.85, 0.75);

    let completed = entries.iter().filter(|entry| entry.final_grade.is_some()).count();
    let pending = entries.len() - completed;
    let average = if completed == 0 {
        "-".to_string()
    } else {
        let total: i64 = entries.iter().filter_map(|entry| entry.final_grade).sum();
        format!("{:.1}", total as f64 / completed as f64)
    };

    document.text(
        MARGIN,
        484.0,
        9.0,
        Font::Regular,
        0.25,
        &format!(
            "Students: {}     Encoded: {completed} of {}     Pending: {pending}     Class average: {average}",
            entries.len(),
            entries.len()
        ),
    );
    document.text(
        MARGIN,
        470.0,
        8.0,
        Font::Regular,
        0.45,
        &format!(
            "Weights: written works {}%  |  performance tasks {}%  |  quarterly exam {}%",
            weights.written_work, weights.performance_task, weights.quarterly_exam
        ),
    );
}

fn draw_continuation_header(document: &mut PdfDocument, classroom: &Classroom) {
    document.text(MARGIN, 558.0, 7.5, Font::Bold, 0.45, "CLASS RECORD - CONTINUED");
    draw_logo(document, CONTENT_RIGHT, 541.0, 12.0, false);
    document.text(
        MARGIN,
        541.0,
        12.0,
        Font::Bold,
        0.12,
        &fit_text(
            &format!("{} - {}", classroom.name, classroom.section),
            CONTENT_RIGHT - MARGIN,
            12.0,
        ),
    );
    document.line(MARGIN, 532.0, CONTENT_RIGHT, 532.0, 0.85, 0.75);
}

fn draw_logo(document: &mut PdfDocument, right: f64, baseline: f64, size: f64, with_tagline: bool) {
    let word = "Klase";
    let dot = ".";
    let word_width = text_width(word, size);
    let dot_width = text_width(dot, size);
    let mut cursor = right;

    if with_tagline {
        let tagline = "ACADEMIC RECORDS";
        let tagline_size = 6.5;
        let tagline_x = right - text_width(tagline, tagline_size);
        let divider_x = tagline_x - 8.0;

        document.text_colored(
            tagline_x,
            baseline + 4.5,
            tagline_size,
            Font::Regular,
            COLOR_MUTED,
            tagline,
        );
        document.line_colored(divider_x, baseline, divider_x, baseline + size * 0.72, COLOR_LINE, 0.6);

        cursor = divider_x - 8.0;
    }

    let dot_x = cursor - dot_width;
    let word_x = dot_x - word_width;

    document.text_colored(word_x, baseline, size, Font::Bold, COLOR_INK, word);
    document.text_colored(dot_x, baseline, size, Font::Bold, COLOR_ACCENT, dot);
}

fn draw_table_header(document: &mut PdfDocument, top: f64, weights: GradingSystem) {
    let bottom = top - HEADER_HEIGHT;
    document.fill_rect(MARGIN, bottom, CONTENT_RIGHT - MARGIN, HEADER_HEIGHT, 0.93);

    let label_y = bottom + 16.0;
    let weight_y = bottom + 6.0;
    let label = Font::Bold;
    let ink = 0.3;

    document.text_center(INDEX_CENTER, label_y, 7.0, label, ink, "#");
    document.text(NAME_LEFT, label_y, 7.0, label, ink, "STUDENT");
    document.text_right(WRITTEN_RIGHT, label_y, 7.0, label, ink, "WRITTEN WORKS");
    document.text_right(PERFORMANCE_RIGHT, label_y, 7.0, label, ink, "PERFORMANCE TASKS");
    document.text_right(EXAM_RIGHT, label_y, 7.0, label, ink, "QUARTERLY EXAM");
    document.text_right(FINAL_RIGHT, label_y, 7.0, label, ink, "FINAL GRADE");
    document.text(DESCRIPTOR_LEFT, label_y, 7.0, label, ink, "DESCRIPTOR");

    document.text_right(
        WRITTEN_RIGHT,
        weight_y,
        6.5,
        Font::Regular,
        0.45,
        &format!("{}%", weights.written_work),
    );
    document.text_right(
        PERFORMANCE_RIGHT,
        weight_y,
        6.5,
        Font::Regular,
        0.45,
        &format!("{}%", weights.performance_task),
    );
    document.text_right(
        EXAM_RIGHT,
        weight_y,
        6.5,
        Font::Regular,
        0.45,
        &format!("{}%", weights.quarterly_exam),
    );
}

fn draw_row(document: &mut PdfDocument, top: f64, number: usize, entry: &GradebookEntry) {
    let bottom = top - ROW_HEIGHT;
    let baseline = bottom + 6.5;

    document.text_center(INDEX_CENTER, baseline, 8.0, Font::Regular, 0.45, &number.to_string());
    document.text(
        NAME_LEFT,
        baseline,
        8.5,
        Font::Regular,
        0.16,
        &fit_text(&entry.name, NAME_MAX_WIDTH, 8.5),
    );
    draw_score(document, WRITTEN_RIGHT, baseline, entry.written_work);
    draw_score(document, PERFORMANCE_RIGHT, baseline, entry.performance_task);
    draw_score(document, EXAM_RIGHT, baseline, entry.quarterly_exam);

    match entry.final_grade {
        Some(final_grade) => {
            document.text_right(FINAL_RIGHT, baseline, 8.5, Font::Bold, 0.16, &final_grade.to_string())
        }
        None => document.text_right(FINAL_RIGHT, baseline, 8.5, Font::Regular, 0.55, "-"),
    }

    match entry.descriptor {
        Some(descriptor) => document.text(
            DESCRIPTOR_LEFT,
            baseline,
            8.0,
            Font::Regular,
            0.35,
            &fit_text(descriptor, DESCRIPTOR_MAX_WIDTH, 8.0),
        ),
        None => document.text(DESCRIPTOR_LEFT, baseline, 8.0, Font::Regular, 0.55, "Pending"),
    }

    document.line(MARGIN, bottom, CONTENT_RIGHT, bottom, 0.9, 0.4);
}

fn draw_score(document: &mut PdfDocument, right: f64, baseline: f64, value: Option<i64>) {
    match value {
        Some(value) => document.text_right(right, baseline, 8.5, Font::Regular, 0.16, &value.to_string()),
        None => document.text_right(right, baseline, 8.5, Font::Regular, 0.55, "-"),
    }
}

fn draw_footer(document: &mut PdfDocument, teacher: &User, page: usize, pages: usize) {
    document.line(MARGIN, 34.0, CONTENT_RIGHT, 34.0, 0.88, 0.5);
    document.text(
        MARGIN,
        22.0,
        8.0,
        Font::Regular,
        0.45,
        &format!("Prepared by {}", teacher.name),
    );
    document.text_right(
        CONTENT_RIGHT,
        22.0,
        8.0,
        Font::Regular,
        0.45,
        &format!("Page {page} of {pages}"),
    );
}

fn slug(text: &str) -> String {
    let mut result = String::new();

    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(ch.to_ascii_lowercase());
        } else if !result.is_empty() && !result.ends_with('-') {
            result.push('-');
        }
    }

    result.trim_end_matches('-').to_string()
}

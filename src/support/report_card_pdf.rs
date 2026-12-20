use super::pdf::{Font, PdfDocument, fit_text, text_width};

const PAGE_WIDTH: f64 = 595.0;
const PAGE_HEIGHT: f64 = 842.0;
const MARGIN_X: f64 = 34.0;
const CONTENT_RIGHT: f64 = PAGE_WIDTH - MARGIN_X;
const CONTENT_WIDTH: f64 = CONTENT_RIGHT - MARGIN_X;
const CONTENT_TOP: f64 = 31.0;

const DESCRIPTORS: [(&str, &str, &str); 5] = [
    ("90-100", "Advancing", "Passed"),
    ("80-89", "Benchmarking", "Passed"),
    ("75-79", "Connecting", "Passed"),
    ("65-74", "Developing", "Failed"),
    ("0-64", "Emerging", "Failed"),
];

const DEPED_INK: (f64, f64, f64) = (0.075, 0.075, 0.075);
const DEPED_LINE: (f64, f64, f64) = (0.169, 0.169, 0.169);
const DEPED_BLUE: (f64, f64, f64) = (0.114, 0.247, 0.478);
const DEPED_GOLD: (f64, f64, f64) = (0.690, 0.541, 0.180);
const DEPED_CREAM: (f64, f64, f64) = (0.965, 0.949, 0.890);
const DEPED_HEADER: (f64, f64, f64) = (0.925, 0.925, 0.925);

const KLASE_INK: (f64, f64, f64) = (0.125, 0.145, 0.122);
const KLASE_LABEL: (f64, f64, f64) = (0.231, 0.259, 0.227);
const KLASE_MUTED: (f64, f64, f64) = (0.424, 0.451, 0.412);
const KLASE_LINE: (f64, f64, f64) = (0.765, 0.804, 0.769);
const KLASE_STRONG_LINE: (f64, f64, f64) = (0.604, 0.655, 0.608);
const KLASE_ACCENT: (f64, f64, f64) = (0.275, 0.420, 0.337);
const KLASE_ACCENT_DEEP: (f64, f64, f64) = (0.169, 0.267, 0.212);
const KLASE_HEADER_BG: (f64, f64, f64) = (0.914, 0.937, 0.914);
const KLASE_AVERAGE_BG: (f64, f64, f64) = (0.957, 0.969, 0.953);
const KLASE_COMMENT_BG: (f64, f64, f64) = (0.969, 0.976, 0.965);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GradeGroup {
    Core,
    Elective,
    Custom,
}

pub struct GradeRow {
    pub name: String,
    pub group: GradeGroup,
    pub subgroup: Option<String>,
    pub term_1: Option<i64>,
    pub term_2: Option<i64>,
    pub term_3: Option<i64>,
    pub final_grade: Option<i64>,
    pub remarks: Option<String>,
}

pub struct AttendanceRow {
    pub month: String,
    pub class_days: Option<i64>,
    pub days_present: Option<i64>,
    pub days_absent: Option<i64>,
}

pub struct ReportCardPdfData {
    pub template: String,
    pub student_name: String,
    pub section: String,
    pub school_year: String,
    pub adviser: String,
    pub region: String,
    pub division: String,
    pub district: String,
    pub municipality: String,
    pub school_name: String,
    pub lrn: String,
    pub age: String,
    pub sex: String,
    pub grade_level: String,
    pub track: String,
    pub term_1_remarks: String,
    pub term_2_remarks: String,
    pub term_3_remarks: String,
    pub attendance: Vec<AttendanceRow>,
    pub grades: Vec<GradeRow>,
    pub general_average: Option<i64>,
}

struct Theme {
    body: Font,
    bold: Font,
    italic: Font,
    ink: (f64, f64, f64),
    label: (f64, f64, f64),
    muted: (f64, f64, f64),
    line: (f64, f64, f64),
    accent_deep: (f64, f64, f64),
    heading_size: f64,
    body_size: f64,
    table_size: f64,
    table_line_width: f64,
    header_bg: Option<(f64, f64, f64)>,
    attendance_header_bg: Option<(f64, f64, f64)>,
    header_text: (f64, f64, f64),
    average_bg: Option<(f64, f64, f64)>,
    comment_bg: Option<(f64, f64, f64)>,
    comment_border: (f64, f64, f64),
    comment_min_height: f64,
    underline_color: (f64, f64, f64),
    final_bold: bool,
}

fn deped_theme() -> Theme {
    Theme {
        body: Font::Serif,
        bold: Font::SerifBold,
        italic: Font::SerifItalic,
        ink: DEPED_INK,
        label: DEPED_INK,
        muted: (0.32, 0.32, 0.32),
        line: DEPED_LINE,
        accent_deep: DEPED_INK,
        heading_size: 9.375,
        body_size: 8.625,
        table_size: 8.25,
        table_line_width: 0.65,
        header_bg: None,
        attendance_header_bg: Some(DEPED_HEADER),
        header_text: DEPED_INK,
        average_bg: None,
        comment_bg: None,
        comment_border: DEPED_LINE,
        comment_min_height: 79.5,
        underline_color: DEPED_LINE,
        final_bold: false,
    }
}

fn klase_theme() -> Theme {
    Theme {
        body: Font::Regular,
        bold: Font::Bold,
        italic: Font::Italic,
        ink: KLASE_INK,
        label: KLASE_LABEL,
        muted: KLASE_MUTED,
        line: KLASE_LINE,
        accent_deep: KLASE_ACCENT_DEEP,
        heading_size: 8.625,
        body_size: 8.25,
        table_size: 7.875,
        table_line_width: 0.75,
        header_bg: Some(KLASE_HEADER_BG),
        attendance_header_bg: Some(KLASE_HEADER_BG),
        header_text: KLASE_ACCENT_DEEP,
        average_bg: Some(KLASE_AVERAGE_BG),
        comment_bg: Some(KLASE_COMMENT_BG),
        comment_border: KLASE_LINE,
        comment_min_height: 73.5,
        underline_color: KLASE_STRONG_LINE,
        final_bold: true,
    }
}

pub fn render(data: &ReportCardPdfData) -> Vec<u8> {
    let mut document = PdfDocument::new_a4_portrait();

    if data.template == "klase" {
        draw_klase(&mut document, data);
    } else {
        draw_deped(&mut document, data);
    }

    document.into_bytes()
}

fn draw_deped(document: &mut PdfDocument, data: &ReportCardPdfData) {
    let theme = deped_theme();

    document.new_page();
    draw_deped_letterhead(document, data);
    draw_identity_section(document, &theme, data, 163.0, 15.5, 8.25, 0.6);
    let mut baseline = draw_dear_parents(document, &theme, 216.0);
    baseline += 12.0;
    let heading = "LEARNING PROGRESS AND ACHIEVEMENT";
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        baseline,
        theme.heading_size,
        theme.bold,
        theme.accent_deep,
        heading,
    );
    let table_top = baseline + 6.0;
    let table_bottom = draw_grade_table(document, &theme, table_top, data);
    let descriptors_top = table_bottom + 14.0;
    draw_descriptors(document, &theme, descriptors_top);

    document.new_page();
    draw_report_page_two(document, &theme, data, PageTwoStyle::Deped);
}

fn draw_klase(document: &mut PdfDocument, data: &ReportCardPdfData) {
    let theme = klase_theme();

    document.new_page();
    draw_klase_letterhead(document, data);
    let title_top = 89.0;
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        title_top,
        12.4,
        theme.bold,
        theme.ink,
        "LEARNER'S PERFORMANCE REPORT",
    );
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        title_top + 12.0,
        7.9,
        theme.body,
        theme.muted,
        &format!("School Year {}", data.school_year),
    );
    draw_identity_section(document, &theme, data, title_top + 25.0, 14.0, 7.9, 0.55);
    let mut baseline = draw_dear_parents(document, &theme, title_top + 75.0);
    baseline += 10.0;
    let heading = "LEARNING PROGRESS AND ACHIEVEMENT";
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        baseline,
        theme.heading_size,
        theme.bold,
        theme.accent_deep,
        heading,
    );
    let table_top = baseline + 6.0;
    let table_bottom = draw_grade_table(document, &theme, table_top, data);
    let descriptors_top = table_bottom + 12.0;
    draw_descriptors(document, &theme, descriptors_top);

    document.new_page();
    draw_report_page_two(document, &theme, data, PageTwoStyle::Klase);
}

fn draw_deped_letterhead(document: &mut PdfDocument, data: &ReportCardPdfData) {
    let seal_center_x = MARGIN_X + 34.0;
    let seal_center_top = CONTENT_TOP + 34.0;

    document.fill_circle_colored(seal_center_x, PAGE_HEIGHT - seal_center_top, 34.0, DEPED_CREAM);
    document.stroke_circle_colored(seal_center_x, PAGE_HEIGHT - seal_center_top, 33.0, DEPED_BLUE, 2.2);
    document.stroke_circle_colored(seal_center_x, PAGE_HEIGHT - seal_center_top, 25.0, DEPED_GOLD, 0.9);
    text_center(
        document,
        seal_center_x,
        seal_center_top - 3.0,
        5.6,
        Font::Bold,
        DEPED_BLUE,
        "DEPED",
    );
    text_center(
        document,
        seal_center_x,
        seal_center_top + 2.5,
        7.0,
        Font::Serif,
        DEPED_GOLD,
        "*",
    );
    text_center(
        document,
        seal_center_x,
        seal_center_top + 10.5,
        4.6,
        Font::Bold,
        DEPED_BLUE,
        "PH",
    );

    let logo_center_x = CONTENT_RIGHT - 34.0;
    document.stroke_circle_colored(logo_center_x, PAGE_HEIGHT - seal_center_top, 34.0, DEPED_INK, 0.8);
    text_center(
        document,
        logo_center_x,
        seal_center_top - 1.0,
        6.0,
        Font::Serif,
        DEPED_INK,
        "School",
    );
    text_center(
        document,
        logo_center_x,
        seal_center_top + 7.5,
        6.0,
        Font::Serif,
        DEPED_INK,
        "logo",
    );

    let center = PAGE_WIDTH / 2.0;
    let mut baseline = CONTENT_TOP + 12.0;

    text_center(
        document,
        center,
        baseline,
        8.25,
        Font::Serif,
        DEPED_INK,
        "Republic of the Philippines",
    );
    baseline += 10.5;
    text_center(
        document,
        center,
        baseline,
        8.25,
        Font::Serif,
        DEPED_INK,
        "Department of Education",
    );
    baseline += 10.5;
    let region = if data.region.trim().is_empty() {
        "Region I"
    } else {
        data.region.trim()
    };
    text_center(document, center, baseline, 8.25, Font::Serif, DEPED_INK, region);
    baseline += 11.5;

    let label = "SCHOOLS DIVISION OFFICE OF";
    let label_width = text_width(label, 8.6);
    let line_width = 148.0;
    let row_width = label_width + 3.0 + line_width;
    let row_x = center - row_width / 2.0;
    text(document, row_x, baseline, 8.6, Font::SerifBold, DEPED_INK, label);
    let division_x = row_x + label_width + 3.0;
    hline(
        document,
        division_x,
        division_x + line_width,
        baseline + 2.4,
        DEPED_LINE,
        0.55,
    );
    if !data.division.trim().is_empty() {
        text_center(
            document,
            division_x + line_width / 2.0,
            baseline,
            8.6,
            Font::Serif,
            DEPED_INK,
            &fit_text(data.division.trim(), line_width - 4.0, 8.6),
        );
    }
    baseline += 11.0;

    let district_label = "District";
    let district_line_width = 76.0;
    let district_label_width = text_width(district_label, 8.25);
    let district_row_width = district_label_width + 3.0 + district_line_width;
    let district_x = center - district_row_width / 2.0;
    text(
        document,
        district_x,
        baseline,
        8.25,
        Font::Serif,
        DEPED_INK,
        district_label,
    );
    let district_line_x = district_x + district_label_width + 3.0;
    hline(
        document,
        district_line_x,
        district_line_x + district_line_width,
        baseline + 2.4,
        DEPED_LINE,
        0.55,
    );
    if !data.district.trim().is_empty() {
        text_center(
            document,
            district_line_x + district_line_width / 2.0,
            baseline,
            8.25,
            Font::Serif,
            DEPED_INK,
            &fit_text(data.district.trim(), district_line_width - 4.0, 8.25),
        );
    }
    baseline += 10.5;

    let municipality = if data.municipality.trim().is_empty() {
        "Municipality/City, Province"
    } else {
        data.municipality.trim()
    };
    text_center(document, center, baseline, 8.25, Font::Serif, DEPED_INK, municipality);

    let school_line_x = MARGIN_X + 3.5;
    let school_baseline = CONTENT_TOP + 79.0;
    draw_field(
        document,
        school_line_x,
        school_baseline,
        520.0,
        "School:",
        data.school_name.trim(),
        8.625,
        theme_serif(),
        theme_serif_bold(),
        DEPED_INK,
        DEPED_INK,
        DEPED_LINE,
        0.55,
    );

    text_center(
        document,
        center,
        132.5,
        12.75,
        Font::SerifBold,
        DEPED_INK,
        "LEARNER'S PERFORMANCE REPORT",
    );
    text_center(
        document,
        center,
        145.0,
        9.0,
        Font::Serif,
        DEPED_INK,
        &format!("School Year {}", data.school_year),
    );
}

fn theme_serif() -> Font {
    Font::Serif
}

fn theme_serif_bold() -> Font {
    Font::SerifBold
}

fn draw_klase_letterhead(document: &mut PdfDocument, data: &ReportCardPdfData) {
    let left = MARGIN_X;
    draw_klase_wordmark(document, left, CONTENT_TOP + 18.0, 18.75);
    text(
        document,
        left,
        CONTENT_TOP + 29.5,
        5.25,
        Font::Mono,
        KLASE_MUTED,
        "ACADEMIC RECORDS",
    );

    let school_name = if data.school_name.trim().is_empty() {
        "School name"
    } else {
        data.school_name.trim()
    };
    text_right(
        document,
        CONTENT_RIGHT,
        CONTENT_TOP + 10.0,
        9.4,
        Font::Bold,
        KLASE_INK,
        &fit_text(school_name, 260.0, 9.4),
    );
    text_right(
        document,
        CONTENT_RIGHT,
        CONTENT_TOP + 21.0,
        7.9,
        Font::Regular,
        KLASE_MUTED,
        &fit_text(&data.section, 260.0, 7.9),
    );

    hline(document, left, CONTENT_RIGHT, CONTENT_TOP + 37.0, KLASE_ACCENT, 1.5);
}

fn draw_klase_wordmark(document: &mut PdfDocument, x: f64, baseline: f64, size: f64) {
    let word = "Klase";
    text(document, x, baseline, size, Font::Bold, KLASE_INK, word);
    let dot_x = x + text_width(word, size) + 0.6;
    text(document, dot_x, baseline, size, Font::Bold, KLASE_ACCENT, ".");
}

fn draw_identity_section(
    document: &mut PdfDocument,
    theme: &Theme,
    data: &ReportCardPdfData,
    first_baseline: f64,
    row_gap: f64,
    size: f64,
    underline_width: f64,
) {
    let gap = 9.0;
    let track = (CONTENT_WIDTH - gap * 11.0) / 12.0;
    let w6 = track * 6.0 + gap * 5.0;
    let w2 = track * 2.0 + gap;
    let w4 = track * 4.0 + gap * 3.0;
    let x_name = MARGIN_X;
    let x_age = x_name + w6 + gap;
    let x_sex = x_age + w2 + gap;

    let mut baseline = first_baseline;
    draw_field(
        document,
        x_name,
        baseline,
        w6,
        "Name:",
        data.student_name.trim(),
        size,
        theme.body,
        theme.body,
        theme.ink,
        theme.label,
        theme.underline_color,
        underline_width,
    );
    draw_field(
        document,
        x_age,
        baseline,
        w2,
        "Age:",
        data.age.trim(),
        size,
        theme.body,
        theme.body,
        theme.ink,
        theme.label,
        theme.underline_color,
        underline_width,
    );
    draw_field(
        document,
        x_sex,
        baseline,
        w4,
        "Sex:",
        data.sex.trim(),
        size,
        theme.body,
        theme.body,
        theme.ink,
        theme.label,
        theme.underline_color,
        underline_width,
    );

    baseline += row_gap;
    draw_field(
        document,
        x_name,
        baseline,
        w6,
        "LRN:",
        data.lrn.trim(),
        size,
        theme.body,
        theme.body,
        theme.ink,
        theme.label,
        theme.underline_color,
        underline_width,
    );
    draw_field(
        document,
        x_age,
        baseline,
        w2,
        "Grade:",
        data.grade_level.trim(),
        size,
        theme.body,
        theme.body,
        theme.ink,
        theme.label,
        theme.underline_color,
        underline_width,
    );
    draw_field(
        document,
        x_sex,
        baseline,
        w4,
        "Section:",
        data.section.trim(),
        size,
        theme.body,
        theme.body,
        theme.ink,
        theme.label,
        theme.underline_color,
        underline_width,
    );

    baseline += row_gap;
    draw_field(
        document,
        x_name,
        baseline,
        w6,
        "Track (SHS only)",
        data.track.trim(),
        size,
        theme.body,
        theme.body,
        theme.ink,
        theme.label,
        theme.underline_color,
        underline_width,
    );
}

fn draw_dear_parents(document: &mut PdfDocument, theme: &Theme, baseline: f64) -> f64 {
    let line_gap = theme.body_size * 1.55;
    let mut cursor = baseline;
    text(
        document,
        MARGIN_X,
        cursor,
        theme.body_size,
        theme.body,
        theme.ink,
        "Dear Parents,",
    );
    cursor += line_gap;

    cursor = draw_wrapped_text(
        document,
        MARGIN_X,
        cursor,
        CONTENT_WIDTH,
        24.0,
        theme.body_size,
        theme.body,
        theme.ink,
        "This Performance Report shows the ability and progress your child has made in the different learning areas as well as his/her core values.",
        line_gap,
    );
    cursor = draw_wrapped_text(
        document,
        MARGIN_X,
        cursor,
        CONTENT_WIDTH,
        24.0,
        theme.body_size,
        theme.body,
        theme.ink,
        "The school welcomes you should you desire to know more about your child's progress.",
        line_gap,
    );

    cursor
}

fn draw_descriptors(document: &mut PdfDocument, theme: &Theme, heading_top: f64) {
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        heading_top,
        theme.heading_size,
        theme.bold,
        theme.accent_deep,
        "PERFORMANCE DESCRIPTORS",
    );

    let column_centers = [
        MARGIN_X + CONTENT_WIDTH / 6.0,
        MARGIN_X + CONTENT_WIDTH / 2.0,
        MARGIN_X + CONTENT_WIDTH * 5.0 / 6.0,
    ];

    let mut baseline = heading_top + 14.0;
    let header_size = theme.table_size;
    text_center(
        document,
        column_centers[0],
        baseline,
        header_size,
        theme.bold,
        theme.header_text,
        "Grading Scale",
    );
    text_center(
        document,
        column_centers[1],
        baseline,
        header_size,
        theme.bold,
        theme.header_text,
        "Description",
    );
    text_center(
        document,
        column_centers[2],
        baseline,
        header_size,
        theme.bold,
        theme.header_text,
        "Remarks",
    );

    baseline += 12.5;
    for (scale, description, remarks) in DESCRIPTORS {
        text_center(
            document,
            column_centers[0],
            baseline,
            header_size,
            theme.body,
            theme.ink,
            scale,
        );
        text_center(
            document,
            column_centers[1],
            baseline,
            header_size,
            theme.italic,
            theme.ink,
            description,
        );
        text_center(
            document,
            column_centers[2],
            baseline,
            header_size,
            theme.italic,
            theme.ink,
            remarks,
        );
        baseline += 12.5;
    }
}

fn table_columns() -> [f64; 7] {
    let fractions = [0.42, 0.085, 0.085, 0.085, 0.15, 0.175];
    let mut columns = [MARGIN_X; 7];
    let mut x = MARGIN_X;

    for (index, fraction) in fractions.iter().enumerate() {
        columns[index] = x;
        x += CONTENT_WIDTH * fraction;
    }

    columns[6] = CONTENT_RIGHT;
    columns
}

enum GradeTableRow<'a> {
    Heading(&'static str),
    Subgroup(&'a str),
    Grade(&'a GradeRow),
    Average,
}

fn draw_grade_table(document: &mut PdfDocument, theme: &Theme, top: f64, data: &ReportCardPdfData) -> f64 {
    let columns = table_columns();
    let mut rows: Vec<GradeTableRow> = Vec::new();

    for (index, grade) in data.grades.iter().enumerate() {
        let previous = index.checked_sub(1).and_then(|value| data.grades.get(value));

        if index == 0 && grade.group == GradeGroup::Core {
            rows.push(GradeTableRow::Heading("Core Subjects"));
        }
        if grade.group == GradeGroup::Elective && previous.map(|row| row.group) != Some(GradeGroup::Elective) {
            rows.push(GradeTableRow::Heading("Elective Subjects"));
        }
        if grade.group == GradeGroup::Custom && previous.map(|row| row.group) != Some(GradeGroup::Custom) {
            rows.push(GradeTableRow::Heading("Additional Subjects"));
        }

        let subgroup = grade.subgroup.as_deref();
        let previous_subgroup = previous.and_then(|row| row.subgroup.as_deref());
        if let Some(subgroup) = subgroup
            && previous_subgroup != Some(subgroup)
        {
            rows.push(GradeTableRow::Subgroup(subgroup));
        }

        rows.push(GradeTableRow::Grade(grade));
    }
    rows.push(GradeTableRow::Average);

    let grade_row_count = data.grades.len();
    let max_name_lines = if rows.len() > 18 || grade_row_count > 14 { 1 } else { 2 };
    let mut name_lines: Vec<(usize, Vec<String>)> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if let GradeTableRow::Grade(grade) = row {
            let width = columns[1] - columns[0] - 9.0 - if grade.subgroup.is_some() { 14.0 } else { 0.0 };
            let lines = wrap_limited(&grade.name, width, theme.table_size, max_name_lines);
            name_lines.push((index, lines));
        }
    }

    let header_height = 32.0;
    let mut row_heights: Vec<f64> = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let height = match row {
            GradeTableRow::Heading(_) => 15.0,
            GradeTableRow::Subgroup(_) => 14.0,
            GradeTableRow::Average => 15.5,
            GradeTableRow::Grade(_) => {
                let lines = name_lines
                    .iter()
                    .find(|(row_index, _)| *row_index == index)
                    .map(|(_, lines)| lines.len())
                    .unwrap_or(1);
                (lines as f64 * theme.table_size * 1.25 + 6.0).max(15.5)
            }
        };
        row_heights.push(height);
    }

    let header_bottom = top + header_height;

    if let Some(bg) = theme.header_bg {
        fill_rect(document, columns[0], top, CONTENT_WIDTH, header_height, bg);
    }
    let row_one_baseline = top + 8.0 + theme.table_size * 0.32;
    let row_two_baseline = top + 24.0 + theme.table_size * 0.32;

    draw_cell_lines_center(
        document,
        theme,
        columns[0],
        columns[1],
        top,
        header_height,
        "Learning Areas",
        1,
        theme.table_size,
        theme.bold,
        theme.header_text,
    );
    let term_center = (columns[1] + columns[4]) / 2.0;
    text_center(
        document,
        term_center,
        row_one_baseline,
        theme.table_size,
        theme.bold,
        theme.header_text,
        "TERM",
    );
    for (index, label) in ["1", "2", "3"].iter().enumerate() {
        let center = (columns[index + 1] + columns[index + 2]) / 2.0;
        text_center(
            document,
            center,
            row_two_baseline,
            theme.table_size,
            theme.bold,
            theme.header_text,
            label,
        );
    }
    draw_cell_lines_center(
        document,
        theme,
        columns[4],
        columns[5],
        top,
        header_height,
        "Final\nGrade",
        2,
        theme.table_size,
        theme.bold,
        theme.header_text,
    );
    draw_cell_lines_center(
        document,
        theme,
        columns[5],
        columns[6],
        top,
        header_height,
        "Remarks",
        1,
        theme.table_size,
        theme.bold,
        theme.header_text,
    );

    grid_hline(document, theme, columns[0], columns[6], top, theme.table_line_width);
    grid_hline(
        document,
        theme,
        columns[0],
        columns[6],
        header_bottom,
        theme.table_line_width,
    );
    grid_hline(
        document,
        theme,
        columns[1],
        columns[4],
        top + 16.0,
        theme.table_line_width,
    );

    for x in columns {
        vline(document, x, top, header_bottom, theme.line, theme.table_line_width);
    }

    let mut row_top = header_bottom;
    for (index, row) in rows.iter().enumerate() {
        let height = row_heights[index];
        let row_bottom = row_top + height;

        if matches!(row, GradeTableRow::Average)
            && let Some(bg) = theme.average_bg
        {
            fill_rect(document, columns[0], row_top, CONTENT_WIDTH, height, bg);
        }

        grid_hline(document, theme, columns[0], columns[6], row_top, theme.table_line_width);
        grid_hline(
            document,
            theme,
            columns[0],
            columns[6],
            row_bottom,
            theme.table_line_width,
        );

        match row {
            GradeTableRow::Heading(label) => {
                draw_cell_lines_left(
                    document,
                    theme,
                    columns[0],
                    columns[1],
                    row_top,
                    height,
                    label,
                    1,
                    theme.table_size,
                    theme.bold,
                    theme.accent_deep,
                    3.0,
                );
                for x in columns {
                    vline(document, x, row_top, row_bottom, theme.line, theme.table_line_width);
                }
            }
            GradeTableRow::Subgroup(label) => {
                draw_cell_lines_left(
                    document,
                    theme,
                    columns[0],
                    columns[1],
                    row_top,
                    height,
                    label,
                    1,
                    theme.table_size,
                    theme.body,
                    theme.ink,
                    3.0,
                );
                for x in columns {
                    vline(document, x, row_top, row_bottom, theme.line, theme.table_line_width);
                }
            }
            GradeTableRow::Grade(grade) => {
                let lines = name_lines
                    .iter()
                    .find(|(row_index, _)| *row_index == index)
                    .map(|(_, lines)| lines.clone())
                    .unwrap_or_else(|| vec![grade.name.clone()]);
                let indent = if grade.subgroup.is_some() { 14.0 } else { 0.0 };
                let font = if grade.subgroup.is_some() {
                    theme.italic
                } else {
                    theme.body
                };
                draw_cell_lines_left(
                    document,
                    theme,
                    columns[0],
                    columns[1],
                    row_top,
                    height,
                    &lines.join("\n"),
                    lines.len(),
                    theme.table_size,
                    font,
                    theme.ink,
                    indent + 3.0,
                );

                let values = [
                    grade.term_1.map(|value| value.to_string()).unwrap_or_default(),
                    grade.term_2.map(|value| value.to_string()).unwrap_or_default(),
                    grade.term_3.map(|value| value.to_string()).unwrap_or_default(),
                ];
                for (column_index, value) in values.iter().enumerate() {
                    let x1 = columns[column_index + 1];
                    let x2 = columns[column_index + 2];
                    draw_cell_lines_center(
                        document,
                        theme,
                        x1,
                        x2,
                        row_top,
                        height,
                        value,
                        1,
                        theme.table_size,
                        theme.body,
                        theme.ink,
                    );
                }

                draw_cell_lines_center(
                    document,
                    theme,
                    columns[4],
                    columns[5],
                    row_top,
                    height,
                    &grade.final_grade.map(|value| value.to_string()).unwrap_or_default(),
                    1,
                    theme.table_size,
                    if theme.final_bold { theme.bold } else { theme.body },
                    if theme.final_bold { theme.accent_deep } else { theme.ink },
                );
                draw_cell_lines_center(
                    document,
                    theme,
                    columns[5],
                    columns[6],
                    row_top,
                    height,
                    grade.remarks.as_deref().unwrap_or(""),
                    1,
                    theme.table_size,
                    theme.body,
                    theme.ink,
                );

                for x in columns {
                    vline(document, x, row_top, row_bottom, theme.line, theme.table_line_width);
                }
            }
            GradeTableRow::Average => {
                let label = "General Average";
                text_right(
                    document,
                    columns[4] - 3.0,
                    row_top + height / 2.0 + theme.table_size * 0.32,
                    theme.table_size,
                    theme.bold,
                    theme.accent_deep,
                    label,
                );
                draw_cell_lines_center(
                    document,
                    theme,
                    columns[4],
                    columns[5],
                    row_top,
                    height,
                    &data.general_average.map(|value| value.to_string()).unwrap_or_default(),
                    1,
                    theme.table_size,
                    theme.bold,
                    theme.accent_deep,
                );
                draw_cell_lines_center(
                    document,
                    theme,
                    columns[5],
                    columns[6],
                    row_top,
                    height,
                    "",
                    1,
                    theme.table_size,
                    theme.body,
                    theme.ink,
                );

                for x in [columns[0], columns[4], columns[5], columns[6]] {
                    vline(document, x, row_top, row_bottom, theme.line, theme.table_line_width);
                }
            }
        }

        row_top = row_bottom;
    }

    row_top
}

#[allow(clippy::too_many_arguments)]
fn draw_cell_lines_left(
    document: &mut PdfDocument,
    _theme: &Theme,
    x1: f64,
    x2: f64,
    top: f64,
    height: f64,
    text_value: &str,
    line_count: usize,
    size: f64,
    font: Font,
    color: (f64, f64, f64),
    padding_left: f64,
) {
    let lines: Vec<&str> = if line_count > 1 {
        text_value.split('\n').collect()
    } else {
        vec![text_value]
    };
    let line_gap = size * 1.25;
    let total = (lines.len().saturating_sub(1) as f64) * line_gap + size;
    let mut baseline = top + (height - total) / 2.0 + size * 0.8;

    for line in lines {
        let max_width = x2 - x1 - padding_left - 3.0;
        text(
            document,
            x1 + padding_left,
            baseline,
            size,
            font,
            color,
            &fit_text(line, max_width.max(8.0), size),
        );
        baseline += line_gap;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_cell_lines_center(
    document: &mut PdfDocument,
    _theme: &Theme,
    x1: f64,
    x2: f64,
    top: f64,
    height: f64,
    text_value: &str,
    line_count: usize,
    size: f64,
    font: Font,
    color: (f64, f64, f64),
) {
    let lines: Vec<&str> = if line_count > 1 {
        text_value.split('\n').collect()
    } else {
        vec![text_value]
    };
    let line_gap = size * 1.25;
    let total = (lines.len().saturating_sub(1) as f64) * line_gap + size;
    let mut baseline = top + (height - total) / 2.0 + size * 0.8;
    let center = (x1 + x2) / 2.0;

    for line in lines {
        text_center(
            document,
            center,
            baseline,
            size,
            font,
            color,
            &fit_text(line, (x2 - x1 - 4.0).max(8.0), size),
        );
        baseline += line_gap;
    }
}

fn draw_report_page_two(document: &mut PdfDocument, theme: &Theme, data: &ReportCardPdfData, style: PageTwoStyle) {
    let mut baseline = match style {
        PageTwoStyle::Deped => {
            text_center(
                document,
                PAGE_WIDTH / 2.0,
                CONTENT_TOP + 10.0,
                9.75,
                theme.bold,
                theme.ink,
                "ATTENDANCE RECORD",
            );
            CONTENT_TOP + 28.0
        }
        PageTwoStyle::Klase => {
            draw_klase_page_two_header(document);
            let heading_top = CONTENT_TOP + 28.0;
            text_center(
                document,
                PAGE_WIDTH / 2.0,
                heading_top,
                theme.heading_size,
                theme.bold,
                theme.accent_deep,
                "ATTENDANCE RECORD",
            );
            heading_top + 14.0
        }
    };

    baseline = draw_attendance_table(document, theme, data, baseline);

    baseline += match style {
        PageTwoStyle::Deped => 20.0,
        PageTwoStyle::Klase => 16.0,
    };
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        baseline,
        theme.heading_size,
        theme.bold,
        theme.accent_deep,
        "TEACHER'S COMMENTS/REMARKS",
    );
    baseline += 12.0;
    baseline = draw_comment_boxes(document, theme, data, baseline);

    baseline += match style {
        PageTwoStyle::Deped => 20.0,
        PageTwoStyle::Klase => 16.0,
    };
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        baseline,
        theme.heading_size,
        theme.bold,
        theme.accent_deep,
        "PARENTS/GUARDIAN'S SIGNATURE",
    );
    baseline += 14.0;
    let signature_x = MARGIN_X + CONTENT_WIDTH * 0.24;
    let signature_width = CONTENT_WIDTH * 0.56;
    let signature_label_width = 31.5;
    for term in ["Term 1", "Term 2", "Term 3"] {
        text(
            document,
            signature_x,
            baseline,
            theme.body_size,
            theme.body,
            theme.label,
            term,
        );
        let line_start = signature_x + signature_label_width + 3.0;
        let line_end = signature_x + signature_width;
        hline(
            document,
            line_start,
            line_end,
            baseline + 2.4,
            theme.underline_color,
            0.6,
        );
        baseline += 15.0;
    }

    baseline += match style {
        PageTwoStyle::Deped => 12.0,
        PageTwoStyle::Klase => 10.0,
    };
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        baseline,
        theme.heading_size,
        theme.bold,
        theme.accent_deep,
        "CERTIFICATE OF TRANSFER",
    );
    baseline += 12.0;

    let mut cursor = draw_wrapped_text(
        document,
        MARGIN_X,
        baseline,
        CONTENT_WIDTH,
        0.0,
        theme.body_size,
        theme.body,
        theme.ink,
        "This is to certify that the above-named learner has satisfactorily completed the requirements for the grade level indicated.",
        theme.body_size * 1.5,
    );
    cursor += 3.0;

    cursor = draw_underlined_row(
        document,
        theme,
        MARGIN_X,
        cursor,
        CONTENT_WIDTH,
        "Admitted to Grade:",
        CONTENT_WIDTH * 0.42,
        10.0,
    );
    cursor = draw_underlined_row(
        document,
        theme,
        MARGIN_X,
        cursor,
        CONTENT_WIDTH,
        "Eligible for Admission to Grade:",
        CONTENT_WIDTH * 0.30,
        10.0,
    );
    cursor += 12.0;

    let gutter = 30.0;
    let column_width = (CONTENT_WIDTH - gutter) / 2.0;
    let left_x = MARGIN_X;
    let right_x = MARGIN_X + column_width + gutter;
    let right_center = right_x + column_width / 2.0;

    text(
        document,
        left_x,
        cursor,
        theme.body_size,
        theme.bold,
        theme.ink,
        "Approved:",
    );
    let left_line_top = cursor + 30.0;
    let left_line_width = column_width * 0.62;
    hline(
        document,
        left_x,
        left_x + left_line_width,
        left_line_top,
        theme.underline_color,
        0.6,
    );
    text_center(
        document,
        left_x + left_line_width / 2.0,
        left_line_top + 8.0,
        7.1,
        theme.body,
        theme.label,
        "School Head",
    );

    let adviser = if data.adviser.trim().is_empty() {
        ""
    } else {
        data.adviser.trim()
    };
    let right_line_top = cursor + 32.0;
    text_center(
        document,
        right_center,
        right_line_top - 2.5,
        7.9,
        theme.bold,
        theme.ink,
        &fit_text(adviser, column_width - 4.0, 7.9),
    );
    hline(
        document,
        right_x,
        right_x + column_width,
        right_line_top,
        theme.underline_color,
        0.6,
    );
    text_center(
        document,
        right_center,
        right_line_top + 8.0,
        7.5,
        theme.italic,
        theme.label,
        "Adviser",
    );
    cursor = right_line_top + 20.0;

    cursor += 4.0;
    text_center(
        document,
        PAGE_WIDTH / 2.0,
        cursor,
        theme.heading_size,
        theme.bold,
        theme.accent_deep,
        "CANCELLATION OF ELIGIBILITY TO TRANSFER",
    );
    cursor += 12.0;
    cursor = draw_cancellation_row(document, theme, MARGIN_X, cursor);
    let line_top = cursor + 22.0;
    let line_width = CONTENT_WIDTH * 0.32;
    hline(
        document,
        MARGIN_X,
        MARGIN_X + line_width,
        line_top,
        theme.underline_color,
        0.6,
    );
    text_center(
        document,
        MARGIN_X + line_width / 2.0,
        line_top + 8.0,
        7.9,
        theme.body,
        theme.label,
        "School Head",
    );
}

enum PageTwoStyle {
    Deped,
    Klase,
}

fn draw_klase_page_two_header(document: &mut PdfDocument) {
    draw_klase_wordmark(document, MARGIN_X, CONTENT_TOP + 11.0, 11.25);
    text_right(
        document,
        CONTENT_RIGHT,
        CONTENT_TOP + 9.0,
        5.25,
        Font::Mono,
        KLASE_MUTED,
        "LEARNER'S PERFORMANCE REPORT",
    );
    hline(document, MARGIN_X, CONTENT_RIGHT, CONTENT_TOP + 18.0, KLASE_LINE, 0.7);
}

fn attendance_columns() -> [f64; 14] {
    let mut columns = [MARGIN_X; 14];
    let mut x = MARGIN_X;
    columns[0] = x;
    x += CONTENT_WIDTH * 0.14;
    for column in columns.iter_mut().take(12).skip(1) {
        *column = x;
        x += CONTENT_WIDTH * 0.065;
    }
    columns[12] = x;
    columns[13] = CONTENT_RIGHT;
    columns
}

fn draw_attendance_table(document: &mut PdfDocument, theme: &Theme, data: &ReportCardPdfData, top: f64) -> f64 {
    let columns = attendance_columns();
    let header_height = 22.0;
    let row_height = 19.0;
    let rows = 3usize;
    let table_bottom = top + header_height + row_height * rows as f64;

    if let Some(bg) = theme.attendance_header_bg {
        fill_rect(document, MARGIN_X, top, CONTENT_WIDTH, header_height, bg);
    }

    let header_size = theme.table_size * 0.96;
    draw_cell_lines_center(
        document,
        theme,
        columns[0],
        columns[1],
        top,
        header_height,
        "Month",
        1,
        header_size,
        theme.bold,
        theme.header_text,
    );
    for index in 0..11 {
        let month = data.attendance.get(index).map(|row| row.month.as_str()).unwrap_or("");
        draw_cell_lines_center(
            document,
            theme,
            columns[index + 1],
            columns[index + 2],
            top,
            header_height,
            month,
            1,
            header_size,
            theme.body,
            theme.header_text,
        );
    }
    draw_cell_lines_center(
        document,
        theme,
        columns[12],
        columns[13],
        top,
        header_height,
        "Total",
        1,
        header_size,
        theme.bold,
        theme.header_text,
    );

    grid_hline(document, theme, columns[0], columns[13], top, theme.table_line_width);
    grid_hline(
        document,
        theme,
        columns[0],
        columns[13],
        top + header_height,
        theme.table_line_width,
    );
    for x in columns {
        vline(document, x, top, table_bottom, theme.line, theme.table_line_width);
    }

    let labels = ["No. of Class\nDays", "No. of Days\nPresent", "No. of Days\nAbsent"];
    let values: [fn(&AttendanceRow) -> Option<i64>; 3] =
        [|row| row.class_days, |row| row.days_present, |row| row.days_absent];

    for (row_index, label) in labels.iter().enumerate() {
        let row_top = top + header_height + row_index as f64 * row_height;
        let row_bottom = row_top + row_height;

        let lines: Vec<&str> = label.split('\n').collect();
        let line_gap = theme.table_size * 1.15;
        let total = line_gap + theme.table_size;
        let mut baseline = row_top + (row_height - total) / 2.0 + theme.table_size * 0.8;
        for line in lines {
            text_center(
                document,
                (columns[0] + columns[1]) / 2.0,
                baseline,
                theme.table_size,
                theme.body,
                theme.ink,
                line,
            );
            baseline += line_gap;
        }

        let getter = values[row_index];
        let mut sum: Option<i64> = None;
        for month_index in 0..11 {
            let value = data.attendance.get(month_index).and_then(getter);
            if let Some(value) = value {
                sum = Some(sum.unwrap_or(0) + value);
            }
            draw_cell_lines_center(
                document,
                theme,
                columns[month_index + 1],
                columns[month_index + 2],
                row_top,
                row_height,
                &value.map(|value| value.to_string()).unwrap_or_default(),
                1,
                theme.table_size,
                theme.body,
                theme.ink,
            );
        }
        draw_cell_lines_center(
            document,
            theme,
            columns[12],
            columns[13],
            row_top,
            row_height,
            &sum.map(|value| value.to_string()).unwrap_or_default(),
            1,
            theme.table_size,
            theme.body,
            theme.ink,
        );

        grid_hline(
            document,
            theme,
            columns[0],
            columns[13],
            row_bottom,
            theme.table_line_width,
        );
    }

    table_bottom
}

fn draw_comment_boxes(document: &mut PdfDocument, theme: &Theme, data: &ReportCardPdfData, top: f64) -> f64 {
    let labels = ["Term 1", "Term 2", "Term 3"];
    let remarks = [&data.term_1_remarks, &data.term_2_remarks, &data.term_3_remarks];
    let mut cursor = top;

    for index in 0..3 {
        let inner_width = CONTENT_WIDTH - 15.0;
        let text_value = remarks[index].trim();
        let line_gap = theme.body_size * 1.5;
        let lines = if text_value.is_empty() {
            vec![String::new()]
        } else {
            wrap_text(&text_value.replace('\r', ""), inner_width, theme.body_size)
        };
        let text_height = lines.len() as f64 * line_gap;
        let height = (theme.comment_min_height).max(22.0 + text_height + 6.0);

        if let Some(bg) = theme.comment_bg {
            fill_rect(document, MARGIN_X, cursor, CONTENT_WIDTH, height, bg);
        }
        stroke_rect(
            document,
            MARGIN_X,
            cursor,
            CONTENT_WIDTH,
            height,
            theme.comment_border,
            0.65,
        );

        text(
            document,
            MARGIN_X + 7.5,
            cursor + 13.5,
            8.0,
            theme.bold,
            theme.accent_deep,
            labels[index],
        );

        let mut baseline = cursor + 25.0;
        for line in lines {
            if line.is_empty() {
                break;
            }
            text(
                document,
                MARGIN_X + 7.5,
                baseline,
                theme.body_size,
                theme.body,
                theme.ink,
                &line,
            );
            baseline += line_gap;
        }

        cursor += height + 7.5;
    }

    cursor - 7.5
}

fn draw_cancellation_row(document: &mut PdfDocument, theme: &Theme, x: f64, baseline: f64) -> f64 {
    let admitted_label = "Admitted in:";
    let date_label = "Date:";
    let label_width = text_width(admitted_label, theme.body_size);
    let date_label_width = text_width(date_label, theme.body_size);
    let right_block_width = CONTENT_WIDTH * 0.38;
    let date_x = x + CONTENT_WIDTH - right_block_width;
    let left_end = date_x - 12.0;

    text(
        document,
        x,
        baseline,
        theme.body_size,
        theme.body,
        theme.ink,
        admitted_label,
    );
    hline(
        document,
        x + label_width + 3.0,
        left_end,
        baseline + 2.4,
        theme.underline_color,
        0.6,
    );

    text(
        document,
        date_x,
        baseline,
        theme.body_size,
        theme.body,
        theme.ink,
        date_label,
    );
    hline(
        document,
        date_x + date_label_width + 3.0,
        x + CONTENT_WIDTH,
        baseline + 2.4,
        theme.underline_color,
        0.6,
    );

    baseline + theme.body_size * 1.5
}

#[allow(clippy::too_many_arguments)]
fn draw_underlined_row(
    document: &mut PdfDocument,
    theme: &Theme,
    x: f64,
    baseline: f64,
    width: f64,
    label: &str,
    line_width: f64,
    gap: f64,
) -> f64 {
    text(document, x, baseline, theme.body_size, theme.body, theme.ink, label);
    let label_width = text_width(label, theme.body_size);
    let line_start = x + label_width + 3.0;
    let line_end = (line_start + line_width).min(x + width);
    hline(
        document,
        line_start,
        line_end,
        baseline + 2.4,
        theme.underline_color,
        0.6,
    );

    baseline + gap
}

#[allow(clippy::too_many_arguments)]
fn draw_wrapped_text(
    document: &mut PdfDocument,
    x: f64,
    baseline: f64,
    width: f64,
    first_indent: f64,
    size: f64,
    font: Font,
    color: (f64, f64, f64),
    text_value: &str,
    line_gap: f64,
) -> f64 {
    let lines = wrap_paragraph(text_value, width, first_indent, size);
    let mut cursor = baseline;

    for (index, line) in lines.iter().enumerate() {
        let indent = if index == 0 { first_indent } else { 0.0 };
        text(document, x + indent, cursor, size, font, color, line);
        cursor += line_gap;
    }

    cursor
}

#[allow(clippy::too_many_arguments)]
fn draw_field(
    document: &mut PdfDocument,
    x: f64,
    baseline: f64,
    width: f64,
    label: &str,
    value: &str,
    size: f64,
    value_font: Font,
    label_font: Font,
    value_color: (f64, f64, f64),
    label_color: (f64, f64, f64),
    line_color: (f64, f64, f64),
    line_width: f64,
) {
    let label_width = text_width(label, size);
    text(document, x, baseline, size, label_font, label_color, label);

    let line_start = x + label_width + 3.0;
    let line_end = x + width;
    hline(document, line_start, line_end, baseline + 2.4, line_color, line_width);

    if !value.is_empty() {
        let available = (line_end - line_start - 4.0).max(8.0);
        text(
            document,
            line_start + 2.0,
            baseline,
            size,
            value_font,
            value_color,
            &fit_text(value, available, size),
        );
    }
}

fn text(document: &mut PdfDocument, x: f64, baseline: f64, size: f64, font: Font, color: (f64, f64, f64), value: &str) {
    if value.is_empty() {
        return;
    }

    document.text_colored(x, PAGE_HEIGHT - baseline, size, font, color, value);
}

fn text_center(
    document: &mut PdfDocument,
    center: f64,
    baseline: f64,
    size: f64,
    font: Font,
    color: (f64, f64, f64),
    value: &str,
) {
    if value.is_empty() {
        return;
    }

    let x = center - text_width(value, size) / 2.0;
    text(document, x, baseline, size, font, color, value);
}

fn text_right(
    document: &mut PdfDocument,
    right: f64,
    baseline: f64,
    size: f64,
    font: Font,
    color: (f64, f64, f64),
    value: &str,
) {
    if value.is_empty() {
        return;
    }

    let x = right - text_width(value, size);
    text(document, x, baseline, size, font, color, value);
}

fn hline(document: &mut PdfDocument, x1: f64, x2: f64, top: f64, color: (f64, f64, f64), width: f64) {
    if (x2 - x1).abs() < 0.01 {
        return;
    }

    document.line_colored(x1, PAGE_HEIGHT - top, x2, PAGE_HEIGHT - top, color, width);
}

fn grid_hline(document: &mut PdfDocument, theme: &Theme, x1: f64, x2: f64, top: f64, width: f64) {
    hline(document, x1, x2, top, theme.line, width);
}

fn vline(document: &mut PdfDocument, x: f64, top1: f64, top2: f64, color: (f64, f64, f64), width: f64) {
    if (top2 - top1).abs() < 0.01 {
        return;
    }

    document.line_colored(x, PAGE_HEIGHT - top1, x, PAGE_HEIGHT - top2, color, width);
}

fn fill_rect(document: &mut PdfDocument, x: f64, top: f64, width: f64, height: f64, color: (f64, f64, f64)) {
    document.fill_rect_colored(x, PAGE_HEIGHT - top - height, width, height, color);
}

fn stroke_rect(
    document: &mut PdfDocument,
    x: f64,
    top: f64,
    width: f64,
    height: f64,
    color: (f64, f64, f64),
    line_width: f64,
) {
    hline(document, x, x + width, top, color, line_width);
    hline(document, x, x + width, top + height, color, line_width);
    vline(document, x, top, top + height, color, line_width);
    vline(document, x + width, top, top + height, color, line_width);
}

fn wrap_paragraph(text_value: &str, width: f64, first_indent: f64, size: f64) -> Vec<String> {
    let first_width = (width - first_indent).max(20.0);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    for word in text_value.split_whitespace() {
        let available = if lines.is_empty() { first_width } else { width };
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };

        if text_width(&candidate, size) <= available {
            current = candidate;
            continue;
        }

        if !current.is_empty() {
            lines.push(std::mem::take(&mut current));
        }

        let available_after = width;
        if text_width(word, size) <= available_after {
            current = word.to_string();
        } else {
            let mut chunk = String::new();
            for ch in word.chars() {
                let mut test = chunk.clone();
                test.push(ch);
                if text_width(&test, size) > available_after && !chunk.is_empty() {
                    lines.push(std::mem::take(&mut chunk));
                }
                chunk.push(ch);
            }
            current = chunk;
        }
    }

    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }

    lines
}

fn wrap_text(text_value: &str, max_width: f64, size: f64) -> Vec<String> {
    let normalized = text_value.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = Vec::new();

    for paragraph in normalized.split('\n') {
        if paragraph.trim().is_empty() {
            lines.push(String::new());
            continue;
        }

        let mut wrapped = wrap_paragraph(paragraph, max_width, 0.0, size);
        lines.append(&mut wrapped);
    }

    if lines.is_empty() {
        lines.push(String::new());
    }

    lines
}

fn wrap_limited(text_value: &str, max_width: f64, size: f64, max_lines: usize) -> Vec<String> {
    let mut lines = wrap_text(text_value, max_width, size);
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            let last_trimmed = last.trim_end().to_string();
            *last = fit_text(&format!("{last_trimmed}..."), max_width, size);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

const PAGE_WIDTH: f64 = 842.0;
const PAGE_HEIGHT: f64 = 595.0;
const FONT_REGULAR: u32 = 3;
const FONT_BOLD: u32 = 4;
const FONT_SERIF: u32 = 5;
const FONT_SERIF_BOLD: u32 = 6;
const FONT_SERIF_ITALIC: u32 = 7;
const FONT_MONO: u32 = 8;
const FONT_ITALIC: u32 = 9;
const FIRST_PAGE_OBJECT: usize = 10;

#[derive(Clone, Copy)]
pub enum Font {
    Regular,
    Bold,
    Italic,
    Serif,
    SerifBold,
    SerifItalic,
    Mono,
}

/// Builds a simple, uncompressed PDF document using the built-in Helvetica fonts.
pub struct PdfDocument {
    pages: Vec<String>,
    page_width: f64,
    page_height: f64,
}

impl Default for PdfDocument {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfDocument {
    pub fn new() -> Self {
        Self::with_page_size(PAGE_WIDTH, PAGE_HEIGHT)
    }

    pub fn new_a4_portrait() -> Self {
        Self::with_page_size(595.0, 842.0)
    }

    fn with_page_size(width: f64, height: f64) -> Self {
        Self {
            pages: Vec::new(),
            page_width: width,
            page_height: height,
        }
    }

    pub fn new_page(&mut self) {
        self.pages.push(String::new());
    }

    pub fn text(&mut self, x: f64, y: f64, size: f64, font: Font, gray: f64, text: &str) {
        self.text_colored(x, y, size, font, (gray, gray, gray), text);
    }

    pub fn text_colored(&mut self, x: f64, y: f64, size: f64, font: Font, color: (f64, f64, f64), text: &str) {
        let font = match font {
            Font::Regular => "/F1",
            Font::Bold => "/F2",
            Font::Serif => "/F3",
            Font::SerifBold => "/F4",
            Font::SerifItalic => "/F5",
            Font::Mono => "/F6",
            Font::Italic => "/F7",
        };
        let (red, green, blue) = color;

        self.current_page().push_str(&format!(
            "{red:.3} {green:.3} {blue:.3} rg BT {font} {size} Tf 1 0 0 1 {x:.2} {y:.2} Tm ({}) Tj ET\n",
            encode(text)
        ));
    }

    pub fn text_right(&mut self, right: f64, y: f64, size: f64, font: Font, gray: f64, text: &str) {
        self.text_right_colored(right, y, size, font, (gray, gray, gray), text);
    }

    pub fn text_right_colored(
        &mut self,
        right: f64,
        y: f64,
        size: f64,
        font: Font,
        color: (f64, f64, f64),
        text: &str,
    ) {
        let x = right - measure(text, size);

        self.text_colored(x, y, size, font, color, text);
    }

    pub fn text_center(&mut self, center: f64, y: f64, size: f64, font: Font, gray: f64, text: &str) {
        let x = center - measure(text, size) / 2.0;

        self.text(x, y, size, font, gray, text);
    }

    pub fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64, gray: f64) {
        self.fill_rect_colored(x, y, width, height, (gray, gray, gray));
    }

    pub fn fill_rect_colored(&mut self, x: f64, y: f64, width: f64, height: f64, color: (f64, f64, f64)) {
        let (red, green, blue) = color;

        self.current_page().push_str(&format!(
            "{red:.3} {green:.3} {blue:.3} rg {x:.2} {y:.2} {width:.2} {height:.2} re f\n"
        ));
    }

    pub fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, gray: f64, width: f64) {
        self.line_colored(x1, y1, x2, y2, (gray, gray, gray), width);
    }

    pub fn line_colored(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, color: (f64, f64, f64), width: f64) {
        let (red, green, blue) = color;

        self.current_page().push_str(&format!(
            "{red:.3} {green:.3} {blue:.3} RG {width:.2} w {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S\n"
        ));
    }

    pub fn fill_circle_colored(&mut self, center_x: f64, center_y: f64, radius: f64, color: (f64, f64, f64)) {
        let (red, green, blue) = color;
        let path = circle_path(center_x, center_y, radius);

        self.current_page()
            .push_str(&format!("{red:.3} {green:.3} {blue:.3} rg {path} h f\n"));
    }

    pub fn stroke_circle_colored(
        &mut self,
        center_x: f64,
        center_y: f64,
        radius: f64,
        color: (f64, f64, f64),
        width: f64,
    ) {
        let (red, green, blue) = color;
        let path = circle_path(center_x, center_y, radius);

        self.current_page()
            .push_str(&format!("{red:.3} {green:.3} {blue:.3} RG {width:.2} w {path} h S\n"));
    }

    pub fn into_bytes(self) -> Vec<u8> {
        let page_count = self.pages.len();
        let mut objects = vec![
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            format!(
                "<< /Type /Pages /Kids [{}] /Count {page_count} >>",
                (0..page_count)
                    .map(|index| format!("{} 0 R", FIRST_PAGE_OBJECT + index * 2))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /Encoding /WinAnsiEncoding >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Times-Bold /Encoding /WinAnsiEncoding >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Times-Italic /Encoding /WinAnsiEncoding >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique /Encoding /WinAnsiEncoding >>".to_string(),
        ];

        for (index, content) in self.pages.iter().enumerate() {
            let content_id = FIRST_PAGE_OBJECT + 1 + index * 2;

            objects.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 {FONT_REGULAR} 0 R /F2 {FONT_BOLD} 0 R /F3 {FONT_SERIF} 0 R /F4 {FONT_SERIF_BOLD} 0 R /F5 {FONT_SERIF_ITALIC} 0 R /F6 {FONT_MONO} 0 R /F7 {FONT_ITALIC} 0 R >> >> /Contents {content_id} 0 R >>",
                self.page_width, self.page_height
            ));
            objects.push(format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()));
        }

        let mut pdf = String::from("%PDF-1.4\n");
        let mut offsets = Vec::with_capacity(objects.len());

        for (index, object) in objects.iter().enumerate() {
            offsets.push(pdf.len());
            pdf.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
        }

        let xref_offset = pdf.len();
        pdf.push_str(&format!("xref\n0 {}\n", objects.len() + 1));
        pdf.push_str("0000000000 65535 f \n");

        for offset in offsets {
            pdf.push_str(&format!("{offset:010} 00000 n \n"));
        }

        pdf.push_str(&format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            objects.len() + 1
        ));

        pdf.into_bytes()
    }

    fn current_page(&mut self) -> &mut String {
        self.pages.last_mut().expect("a PDF page must be added before drawing")
    }
}

fn circle_path(cx: f64, cy: f64, radius: f64) -> String {
    let k = radius * 0.552_284_749_8;

    format!(
        "{:.2} {:.2} m {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c",
        cx,
        cy + radius,
        cx + k,
        cy + radius,
        cx + radius,
        cy + k,
        cx + radius,
        cy,
        cx + radius,
        cy - k,
        cx + k,
        cy - radius,
        cx,
        cy - radius,
        cx - k,
        cy - radius,
        cx - radius,
        cy - k,
        cx - radius,
        cy,
        cx - radius,
        cy + k,
        cx - k,
        cy + radius,
        cx,
        cy + radius,
    )
}

pub fn text_width(text: &str, size: f64) -> f64 {
    measure(text, size)
}

pub fn fit_text(text: &str, max_width: f64, size: f64) -> String {
    if measure(text, size) <= max_width {
        return text.to_string();
    }

    let mut fitted = String::new();
    let ellipsis = "...";
    let available = max_width - measure(ellipsis, size);

    for ch in text.chars() {
        let mut candidate = fitted.clone();
        candidate.push(ch);

        if measure(&candidate, size) > available {
            break;
        }

        fitted = candidate;
    }

    fitted.push_str(ellipsis);
    fitted
}

fn measure(text: &str, size: f64) -> f64 {
    let units: f64 = text
        .chars()
        .map(|ch| match ch {
            ' ' => 0.28,
            'i' | 'l' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' => 0.28,
            'm' | 'M' | 'w' | 'W' => 0.83,
            'f' | 't' | 'j' | 'r' => 0.33,
            'A'..='Z' => 0.67,
            '0'..='9' => 0.56,
            _ => 0.52,
        })
        .sum();

    units * size
}

fn encode(text: &str) -> String {
    let mut encoded = String::new();

    for ch in text.chars() {
        match ch {
            '\\' => encoded.push_str("\\\\"),
            '(' => encoded.push_str("\\("),
            ')' => encoded.push_str("\\)"),
            ch => {
                let byte = win_ansi(ch);

                if (0x20..0x7F).contains(&byte) {
                    encoded.push(byte as char);
                } else {
                    encoded.push_str(&format!("\\{byte:03o}"));
                }
            }
        }
    }

    encoded
}

fn win_ansi(ch: char) -> u8 {
    match ch {
        ch if (ch as u32) < 0x80 => ch as u8,
        '€' => 0x80,
        '‚' => 0x82,
        'ƒ' => 0x83,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        'ˆ' => 0x88,
        '‰' => 0x89,
        'Š' => 0x8A,
        '‹' => 0x8B,
        'Œ' => 0x8C,
        'Ž' => 0x8E,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '˜' => 0x98,
        '™' => 0x99,
        'š' => 0x9A,
        '›' => 0x9B,
        'œ' => 0x9C,
        'ž' => 0x9E,
        'Ÿ' => 0x9F,
        ch if (0xA0..=0xFF).contains(&(ch as u32)) => ch as u8,
        _ => b'?',
    }
}

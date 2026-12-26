use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub byte: usize,
    pub line: usize,
    pub column: usize,
    pub utf16_column: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub rule: &'static str,
    pub message: String,
    pub range: Range<Position>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ending {
    Lf,
    CrLf,
    Cr,
}

impl Ending {
    fn name(self) -> &'static str {
        match self {
            Self::Lf => "LF",
            Self::CrLf => "CRLF",
            Self::Cr => "CR",
        }
    }
}

struct Line<'a> {
    body: &'a str,
    ending: Option<Ending>,
    number: usize,
    offset: usize,
    next_offset: usize,
}

impl Line<'_> {
    fn position(&self, prefix: &str) -> Position {
        Position {
            byte: self.offset + prefix.len(),
            line: self.number,
            column: prefix.chars().count(),
            utf16_column: prefix.encode_utf16().count(),
        }
    }
}

fn lines(text: &str) -> impl Iterator<Item = Line<'_>> {
    let mut offset = 0;
    (0..).map_while(move |number| {
        let remaining = &text[offset..];
        if remaining.is_empty() {
            return None;
        }
        let (body, rest) =
            remaining.split_at(remaining.find(['\r', '\n']).unwrap_or(remaining.len()));
        let (ending, width) = match rest.as_bytes() {
            [b'\r', b'\n', ..] => (Some(Ending::CrLf), 2),
            [b'\r', ..] => (Some(Ending::Cr), 1),
            [b'\n', ..] => (Some(Ending::Lf), 1),
            _ => (None, 0),
        };
        let next_offset = offset + body.len() + width;
        let line = Line {
            body,
            ending,
            number,
            offset,
            next_offset,
        };
        offset = next_offset;
        Some(line)
    })
}

pub fn lint(text: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut first_ending = None;
    for line in lines(text) {
        first_ending = first_ending.or(line.ending);
        diagnostics.extend(trailing_whitespace(&line));
        diagnostics.extend(mixed_line_endings(&line, first_ending));
        diagnostics.extend(missing_final_newline(&line));
    }
    diagnostics
}

fn trailing_whitespace(line: &Line) -> Option<Diagnostic> {
    let trimmed = line.body.trim_end_matches([' ', '\t']);
    (trimmed.len() < line.body.len()).then(|| Diagnostic {
        rule: "trailing-whitespace",
        message: "Remove trailing spaces and tabs.".into(),
        range: line.position(trimmed)..line.position(line.body),
    })
}

fn mixed_line_endings(line: &Line, first: Option<Ending>) -> Option<Diagnostic> {
    let actual = line.ending?;
    let expected = first?;
    (actual != expected).then(|| Diagnostic {
        rule: "mixed-line-endings",
        message: format!("Replace {} with {}.", actual.name(), expected.name()),
        range: line.position(line.body)..Position {
            byte: line.next_offset,
            line: line.number + 1,
            column: 0,
            utf16_column: 0,
        },
    })
}

fn missing_final_newline(line: &Line) -> Option<Diagnostic> {
    line.ending.is_none().then(|| {
        let end = line.position(line.body);
        Diagnostic {
            rule: "missing-final-newline",
            message: "Add a final newline.".into(),
            range: end..end,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_empty_and_consistent_text() {
        for text in ["", "\n", "a\rb\r", "a\r\nb\r\n", "a b\nx\ty\n"] {
            assert_eq!(lint(text), []);
        }
    }

    #[test]
    fn reports_exact_unicode_and_newline_ranges_in_source_order() {
        let text = "😀 \t\r\né\na\rb\r\nend ";
        let findings = lint(text);
        assert_eq!(
            findings[0].range.start,
            Position {
                byte: 4,
                line: 0,
                column: 1,
                utf16_column: 2
            }
        );
        assert_eq!(
            findings[1].range.end,
            Position {
                byte: 11,
                line: 2,
                column: 0,
                utf16_column: 0
            }
        );
        assert_eq!(findings[1].message, "Replace LF with CRLF.");
        assert_eq!(findings[2].message, "Replace CR with CRLF.");
        let slices: Vec<_> = findings
            .iter()
            .map(|d| (d.rule, &text[d.range.start.byte..d.range.end.byte]))
            .collect();
        assert_eq!(
            slices,
            [
                ("trailing-whitespace", " \t"),
                ("mixed-line-endings", "\n"),
                ("mixed-line-endings", "\r"),
                ("trailing-whitespace", " "),
                ("missing-final-newline", ""),
            ]
        );
        assert_eq!(lint("\n\r\n")[0].range.end.byte, 3);
    }
}

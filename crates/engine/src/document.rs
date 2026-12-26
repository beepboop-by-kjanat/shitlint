use crate::Position;
use std::ops::Range;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source<'a> {
    Anonymous,
    Path(&'a Path),
    Uri(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
}

pub struct Line<'a> {
    pub offset: usize,
    pub body: &'a str,
    pub ending: Option<LineEnding>,
}

pub struct Document<'a> {
    source: Source<'a>,
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Document<'a> {
    pub fn new(source: Source<'a>, text: &'a str) -> Self {
        let mut starts = vec![0];
        for (byte, ch) in text.match_indices(['\r', '\n']) {
            if ch == "\n" || text.as_bytes().get(byte + 1) != Some(&b'\n') {
                starts.push(byte + 1);
            }
        }
        Self {
            source,
            text,
            starts,
        }
    }

    pub fn source(&self) -> Source<'a> {
        self.source
    }

    pub fn text(&self) -> &'a str {
        self.text
    }

    pub fn line(&self, number: usize) -> Option<Line<'a>> {
        let offset = *self.starts.get(number)?;
        let end = self
            .starts
            .get(number + 1)
            .copied()
            .unwrap_or(self.text.len());
        let raw = &self.text[offset..end];
        let (body, ending) = if let Some(body) = raw.strip_suffix("\r\n") {
            (body, Some(LineEnding::CrLf))
        } else if let Some(body) = raw.strip_suffix('\n') {
            (body, Some(LineEnding::Lf))
        } else if let Some(body) = raw.strip_suffix('\r') {
            (body, Some(LineEnding::Cr))
        } else {
            (raw, None)
        };
        Some(Line {
            offset,
            body,
            ending,
        })
    }

    pub fn lines(&self) -> impl Iterator<Item = Line<'a>> {
        (0..self.starts.len()).filter_map(|number| self.line(number))
    }

    pub fn position(&self, byte: usize) -> Option<Position> {
        let line = self.starts.partition_point(|&offset| offset <= byte) - 1;
        let prefix = self.text.get(self.starts[line]..byte)?;
        if prefix.ends_with('\r') {
            return None;
        }
        Some(Position {
            byte,
            line,
            column: prefix.chars().count(),
            utf16_column: prefix.encode_utf16().count(),
        })
    }

    pub fn range(&self, bytes: Range<usize>) -> Option<Range<Position>> {
        self.text.get(bytes.clone())?;
        Some(self.position(bytes.start)?..self.position(bytes.end)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_unicode_boundaries_crlf_and_eof() {
        let doc = Document::new(Source::Uri("untitled:doc"), "😀\r\né\rx\n");
        assert_eq!(
            doc.lines().map(|l| l.body).collect::<Vec<_>>(),
            ["😀", "é", "x", ""]
        );
        assert_eq!(doc.line(1).unwrap().offset, 6);
        assert!(doc.line(4).is_none());
        assert!(doc.position(1).is_none());
        assert!(doc.position(5).is_none());
        assert!(doc.range(0..12).is_none());
        assert!(doc.range(Range { start: 6, end: 4 }).is_none());
        assert_eq!(doc.range(4..6).unwrap().end.line, 1);
        assert_eq!(
            doc.position(11),
            Some(Position {
                byte: 11,
                line: 3,
                column: 0,
                utf16_column: 0
            })
        );
        assert_eq!(
            Document::new(Source::Anonymous, "")
                .position(0)
                .unwrap()
                .line,
            0
        );
    }
}

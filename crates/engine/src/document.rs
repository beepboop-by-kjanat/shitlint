use std::io::BufRead;
use std::io::BufReader;
use std::io::Read;
use std::io::{self};
use std::ops::Range;
use std::path::Path;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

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

impl LineEnding {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Cr => "\r",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    byte: usize,
    line: usize,
    column: usize,
}

impl Position {
    pub fn byte(self) -> usize {
        self.byte
    }

    pub fn line(self) -> usize {
        self.line
    }

    pub fn column(self) -> usize {
        self.column
    }
}

pub struct Line<'a> {
    offset: usize,
    end: usize,
    body: &'a str,
    ending: Option<LineEnding>,
}

impl<'a> Line<'a> {
    pub fn body(&self) -> &'a str {
        self.body
    }

    pub fn ending(&self) -> Option<LineEnding> {
        self.ending
    }

    pub fn body_range(&self) -> Range<usize> {
        self.offset..self.offset + self.body.len()
    }

    pub fn ending_range(&self) -> Range<usize> {
        self.body_range().end..self.end
    }
}

pub fn read_text(source: impl Read) -> io::Result<String> {
    let mut bytes = Vec::new();
    BufReader::new(source).read_until(0, &mut bytes)?;
    if bytes.last() == Some(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Input contains a NUL byte.",
        ));
    }
    String::from_utf8(bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.utf8_error()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentId(usize);

#[derive(Debug)]
pub struct Document<'a> {
    id: DocumentId,
    source: Source<'a>,
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Document<'a> {
    pub fn new(source: Source<'a>, text: &'a str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = DocumentId(
            NEXT.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                .expect("Document IDs exhausted"),
        );
        let mut starts = vec![0];
        for (byte, ch) in text.match_indices(['\r', '\n']) {
            if ch == "\n" || text.as_bytes().get(byte + 1) != Some(&b'\n') {
                starts.push(byte + 1);
            }
        }
        Self {
            id,
            source,
            text,
            starts,
        }
    }

    pub fn id(&self) -> DocumentId {
        self.id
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
            end,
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
    fn decodes_utf8_and_rejects_binary_input() {
        assert_eq!(read_text("é".as_bytes()).unwrap(), "é");
        for input in [b"x\0".as_slice(), &[255]] {
            assert_eq!(
                read_text(input).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
    }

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

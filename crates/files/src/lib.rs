use ignore::WalkBuilder;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Read;
use std::io::{self};
use std::path::Path;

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

pub fn visit_files(root: &Path, mut visit: impl FnMut(Result<(&Path, String), String>)) {
    for result in WalkBuilder::new(root)
        .require_git(false)
        .sort_by_file_path(Path::cmp)
        .build()
    {
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                visit(Err(error.to_string()));
                continue;
            }
        };
        if let Some(error) = entry.error() {
            visit(Err(error.to_string()));
        }
        let path = entry.path();
        let discovered = entry.depth() > 0;
        if entry.file_type().is_some_and(|kind| kind.is_dir()) {
            continue;
        }
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            if !discovered {
                visit(Err(format!(
                    "{}: Expected a regular file or directory.",
                    path.display()
                )));
            }
            continue;
        }
        match File::open(path).and_then(read_text) {
            Ok(text) => visit(Ok((path, text))),
            Err(error) if discovered && error.kind() == io::ErrorKind::InvalidData => (),
            Err(error) => visit(Err(format!("{}: {error}", path.display()))),
        }
    }
}

use ignore::WalkBuilder;
use shitlint_engine::read_text;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::Path;

pub(crate) fn visit_inputs(
    paths: Vec<OsString>,
    mut visit: impl FnMut(Result<(&Path, String), String>),
) {
    for path in paths {
        if path == "-" {
            visit(
                read_text(io::stdin().lock())
                    .map(|text| (Path::new("-"), text))
                    .map_err(|error| format!("-: {error}")),
            );
        } else {
            visit_files(Path::new(&path), &mut visit);
        }
    }
}

fn visit_files(root: &Path, mut visit: impl FnMut(Result<(&Path, String), String>)) {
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

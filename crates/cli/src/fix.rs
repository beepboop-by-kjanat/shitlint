use crate::Status;
use crate::files::visit_inputs;
use crate::output::report;
use shitlint_engine::Document;
use shitlint_engine::Engine;
use shitlint_engine::Source;
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::io::{self};
use std::path::Path;
use tempfile::NamedTempFile;

pub fn fix(engine: &Engine, paths: Vec<OsString>) -> Status {
    if paths.len() > 1 && paths.iter().any(|path| path == "-") {
        eprintln!("Use 'shitlint fix -' alone to read standard input.");
        return Status::Error;
    }
    for path in &paths {
        let path = Path::new(path);
        if path != Path::new("-")
            && let Some(link) = path
                .components()
                .collect::<std::path::PathBuf>()
                .ancestors()
                .find(|ancestor| ancestor.is_symlink())
        {
            eprintln!(
                "{}: Cannot fix files through symbolic link {}.",
                path.display(),
                link.display()
            );
            return Status::Error;
        }
    }
    let mut status = Status::Clean;
    let mut stdout = io::stdout().lock();
    visit_inputs(paths, |result| {
        let findings = result.and_then(|(path, text)| {
            let stdin = path == Path::new("-");
            let source = if stdin {
                Source::Anonymous
            } else {
                Source::Path(path)
            };
            let fixed = engine
                .fix(&Document::new(source, &text))
                .map_err(|error| format!("{}: {error}", path.display()))?;
            if stdin {
                stdout
                    .write_all(fixed.as_bytes())
                    .and_then(|_| stdout.flush())
            } else if fixed != text {
                replace(path, &text, &fixed)
            } else {
                Ok(())
            }
            .map_err(|error| format!("{}: {error}", path.display()))?;
            Ok((path, engine.lint(&Document::new(source, &fixed))))
        });
        status = status.max(report(io::stderr(), io::stderr(), findings));
    });
    status
}

fn replace(path: &Path, original: &str, fixed: &str) -> io::Result<()> {
    let parent = path.parent().unwrap_or(Path::new("."));
    let mut staged = NamedTempFile::new_in(parent)?;
    staged.write_all(fixed.as_bytes())?;
    let metadata = path.symlink_metadata()?;
    if !metadata.is_file() || metadata.permissions().readonly() {
        return Err(io::Error::other("Expected a writable regular file."));
    }
    #[cfg(unix)]
    if std::os::unix::fs::MetadataExt::nlink(&metadata) != 1 {
        return Err(io::Error::other(
            "Cannot replace a file with multiple hard links.",
        ));
    }
    fs::OpenOptions::new().write(true).open(path)?;
    if fs::read(path)? != original.as_bytes() {
        return Err(io::Error::other(
            "The file changed during linting. Run the command again.",
        ));
    }
    staged.as_file().set_permissions(metadata.permissions())?;
    staged.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_to_overwrite_a_concurrent_change() {
        let root = tempfile::tempdir_in(".").unwrap();
        let path = root.path().join("input");
        fs::write(&path, "new").unwrap();
        assert!(replace(&path, "old", "fixed").is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "new");
    }

    #[test]
    fn conflicting_fixes_leave_the_file_untouched() {
        let dir = tempfile::tempdir_in(".").unwrap();
        let file = dir.path().join("input");
        fs::write(&file, "abc").unwrap();
        let engine = Engine::new([shitlint_engine::Rule::new("test", |_, reporter| {
            reporter.report_replacement(0..2, "first", "a").unwrap();
            reporter.report_replacement(1..3, "second", "b").unwrap();
        })])
        .unwrap();
        assert_eq!(
            fix(&engine, vec![file.clone().into_os_string()]),
            Status::Error
        );
        assert_eq!(fs::read_to_string(file).unwrap(), "abc");
    }
}

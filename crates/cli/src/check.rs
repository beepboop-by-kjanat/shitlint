use crate::Status;
use crate::files::visit_inputs;
use crate::output::report;
use shitlint_engine::Document;
use shitlint_engine::Engine;
use shitlint_engine::Source;
use std::ffi::OsString;
use std::io;
use std::path::Path;

pub fn check(engine: &Engine, paths: Vec<OsString>) -> Status {
    let mut status = Status::Clean;
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    visit_inputs(paths, |result| {
        let findings = result.map(|(path, text)| {
            let source = if path == Path::new("-") {
                Source::Anonymous
            } else {
                Source::Path(path)
            };
            (path, engine.lint(&Document::new(source, &text)))
        });
        status = status.max(report(&mut stdout, &mut stderr, findings));
    });
    status
}

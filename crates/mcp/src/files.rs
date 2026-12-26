use cap_std::fs::Dir;
use shitlint_engine::read_text;
use std::path::Component;
use std::path::Path;

pub(crate) fn read_file(root: &Dir, path: &Path) -> Result<String, String> {
    if path
        .components()
        .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir))
    {
        return Err("Supply a relative path inside the working directory.".into());
    }
    if !root.metadata(path).map_err(|e| e.to_string())?.is_file() {
        return Err("Expected a regular file.".into());
    }
    root.open(path)
        .and_then(read_text)
        .map_err(|e| e.to_string())
}

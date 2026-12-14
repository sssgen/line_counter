use std::fs;
use std::path::{Path, PathBuf};

pub fn load_ignore_list(path_to_file: &Path) -> Result<Vec<PathBuf>, String> {
    let contents = fs::read_to_string(path_to_file).map_err(|e| {
        format!("cannot read {}: {}", path_to_file.display(), e)
    })?;

    let list: Vec<PathBuf> = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(PathBuf::from)
        .collect();

    Ok(list)
}
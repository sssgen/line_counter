use std::fs;
use std::{
    path::{Path, PathBuf}, process,
};

use crate::counter::is_inside_ignore_list;

pub fn collect_files (
    root_dir: &Path, 
    files: &mut Vec<PathBuf>,
    ignore_list: &Vec<PathBuf>,
) -> Result<(), String> {
    let entries = fs::read_dir(root_dir).map_err(|err| {
        format!("Cannot read root directory {}: {}", root_dir.display(), err)
    })?;

    for entry in entries {
        let entry = entry.map_err(|err| format!("read_dir entry: {}", err))?;
        let path = entry.path();

        if is_inside_ignore_list(&path, &ignore_list) { continue; };

        if path.is_dir() {
            collect_files(&path, files, ignore_list).unwrap_or_else(|err| {
                println!("Error occured while going through root directory: {}", err);
                process::exit(1);
            });
        }

        files.push(path);
    }

    // println!("entries: {:?}", entries);

    Ok(())
}
use std::{
    path::{Path, PathBuf},
};

pub fn is_inside_ignore_list (path: &Path, ignore_list: &[PathBuf]) -> bool {
    let mut ignore = false;

    for ignored_path in ignore_list {
        if path == ignored_path.as_path() { 
            ignore = true;

            return ignore
        }
    }

    ignore
}
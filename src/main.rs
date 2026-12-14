use colored::*;
use std::{
    env, path::{Path, PathBuf}, process,
};

mod config;
use config::Config;

mod counter;
use counter::count_lines;
use counter::collect_files;

use crate::config::load_ignore_list;

fn main() {
    let args:Vec<String> = env::args().collect();

    let config = Config::new(&args).unwrap_or_else(|err| {
        println!("Error occured while parsing arguments: {}", err.red());
        process::exit(1);
    });

    let path_to_ignore_list = Path::new("./.ignore_list");
    let ignore_list = load_ignore_list(path_to_ignore_list).unwrap_or_else(|err| {
        println!("An error occured while loading ignore list: {}. {}", err, "Continued with using empty value.".yellow());
        let empty_value: Vec<PathBuf> = Vec::new();
        
        empty_value
    });

    let mut files: Vec<PathBuf> = Vec::new();
    collect_files(Path::new(&config.path), &mut files, &ignore_list).unwrap_or_else(|err| {
        println!("Error occured while going through root directory: {}", err);
        process::exit(1);
    });

    println!("Counting lines inside {}", config.path.green());
    
    for file_path in files {
        if file_path.is_dir() { continue };

        let line_count = count_lines(&file_path).unwrap_or_else(|err| {
            println!("Error occured while counting lines: {}", err.red());
    
            0
        });

        println!("{} {}", file_path.display(), line_count);
    }


    // println!("{}", line_count);
}

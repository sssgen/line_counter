use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

pub fn count_lines (path: &Path) -> Result<usize, String> {
    let file = match File::open(path) {
        Ok(f) => {f},
        Err(err) => return Err(format!("Error while reading file occured: {}", err)),
    };
    let reader = BufReader::new(file);

    let mut count = 0;

    for line in reader.lines() {
        match line {
            Ok(_) => count += 1,
            Err(err) => return Err(format!("Error while reading line occured: {}", err)),
        }
    }

    Ok(count)
}
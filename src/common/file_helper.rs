use std::io;
use std::fs::File;
use std::path::{PathBuf, MAIN_SEPARATOR};
use mktemp::Temp;

pub fn stdin_to_file() -> Result<Temp, io::Error> {
    let tmp_file = Temp::new_file()?;
    let path = tmp_file.as_ref().to_path_buf();
    let mut file = File::create(&path)?;
    io::copy(&mut io::stdin(), &mut file)?;
    Ok(tmp_file)
}

pub fn open_file(path: &Option<PathBuf>) -> Result<(File, PathBuf), io::Error> {
    match path {
        Some(path) => {
            let file = File::open(path)?;
            Ok((file, path.clone()))
        },
        None => {
            let tmp_file = stdin_to_file()?;
            let path = tmp_file.as_ref().to_path_buf();
            let file = File::open(&path)?;
            Ok((file, path))
        }
    }
}

pub fn sanitize_path(path: &PathBuf) -> PathBuf {
    let invalid_chars: &[char] = &[
        '\0', // null byte - all OS
        '/', '\\', // separator issues
        ':', '*', '?', '"', '<', '>', '|', // Windows
    ];

    let mut sanitized = String::new();

    for component in path.components() {
        let part = component.as_os_str().to_string_lossy();
        let clean: String = part
            .chars()
            .filter(|c| !invalid_chars.contains(c) && !c.is_control())
            .collect();

        if !clean.is_empty() {
            if !sanitized.is_empty() {
                sanitized.push(MAIN_SEPARATOR);
            }
            sanitized.push_str(&clean);
        }
    }

    PathBuf::from(sanitized)
}

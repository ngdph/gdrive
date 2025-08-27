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

#[cfg(target_os = "windows")]
const INVALID_CHARS: &[char] = &['\0', '/', '\\', ':', '*', '?', '"', '<', '>', '|'];
#[cfg(not(target_os = "windows"))]
const INVALID_CHARS: &[char] = &['\0'];

pub fn sanitize_path(path: &PathBuf, is_absolute: bool) -> PathBuf {
    let s = path.to_string_lossy();

    #[cfg(target_os = "windows")]
    let (prefix, rest) = if s.starts_with(r"\\?\") {
        (Some(String::from(r"\\?\")), &s[4..])
    } else {
        (None, s.as_ref())
    };

    #[cfg(not(target_os = "windows"))]
    let (prefix, rest) = (None, s.as_ref());

    // Chia path ra các thành phần (bằng cả '/' và '\')
    let parts: Vec<&str> = rest.split(|c| c == '/' || c == '\\').collect();

    let mut sanitized = String::new();
    if let Some(p) = prefix {
        sanitized.push_str(&p);
    }

    let mut first = true;
    for part in parts {
        if part.is_empty() {
            continue;
        }

        #[cfg(target_os = "windows")]
        let clean = if is_absolute && first && part.len() == 2 && part.chars().nth(1) == Some(':') {
            part.to_string() // giữ nguyên drive letter "D:"
        } else {
            part.chars()
                .map(|c| if INVALID_CHARS.contains(&c) || c.is_control() { '_' } else { c })
                .collect::<String>()
        };

        #[cfg(not(target_os = "windows"))]
        let clean: String = part
            .chars()
            .map(|c| if INVALID_CHARS.contains(&c) || c.is_control() { '_' } else { c })
            .collect();

        if !sanitized.is_empty() && !sanitized.ends_with('\\') && !sanitized.ends_with('/') {
            sanitized.push(std::path::MAIN_SEPARATOR);
        }
        sanitized.push_str(&clean);

        first = false;
    }

    PathBuf::from(sanitized)
}
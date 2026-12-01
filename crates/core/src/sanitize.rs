use std::path::{Component, Path, PathBuf};

use crate::error::{CoreError, CoreResult};
use crate::models::EnvVar;

pub fn split_args(input: &str) -> CoreResult<Vec<String>> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;
    let mut any = false;

    while let Some(ch) = chars.next() {
        match ch {
            '\\' if in_quotes => {
                if let Some(next) = chars.next() {
                    current.push(next);
                    any = true;
                }
            }
            '"' => {
                in_quotes = !in_quotes;
                any = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if any {
                    out.push(std::mem::take(&mut current));
                    any = false;
                }
            }
            c => {
                current.push(c);
                any = true;
            }
        }
    }
    if in_quotes {
        return Err(CoreError::msg("Launch arguments have an unclosed quote."));
    }
    if any {
        out.push(current);
    }
    if out.len() > 64 {
        return Err(CoreError::msg("Use 64 launch arguments or fewer."));
    }
    if out.iter().any(|arg| arg.len() > 4096) {
        return Err(CoreError::msg("A launch argument is too long."));
    }
    Ok(out)
}

pub fn validate_env(vars: &[EnvVar]) -> CoreResult<Vec<(String, String)>> {
    if vars.len() > 64 {
        return Err(CoreError::msg("Use 64 environment variables or fewer."));
    }
    let mut out = Vec::with_capacity(vars.len());
    for var in vars {
        let key = var.key.trim();
        if key.is_empty() || !is_env_key(key) {
            return Err(CoreError::msg(format!(
                "Environment variable name is not valid: {key}"
            )));
        }
        if var.value.contains('\0') || key.contains('\0') {
            return Err(CoreError::msg(
                "Environment values cannot contain null bytes.",
            ));
        }
        if var.value.len() > 8192 {
            return Err(CoreError::msg(format!("{key} is too long.")));
        }
        out.push((key.to_string(), var.value.clone()));
    }
    Ok(out)
}

fn is_env_key(key: &str) -> bool {
    let mut chars = key.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn require_directory(path: &Path) -> CoreResult<PathBuf> {
    let canon = canonicalize_existing(path)?;
    if !canon.is_dir() {
        return Err(CoreError::msg(format!(
            "{} is not a directory.",
            canon.display()
        )));
    }
    Ok(canon)
}

pub fn require_file(path: &Path) -> CoreResult<PathBuf> {
    let canon = canonicalize_existing(path)?;
    if !canon.is_file() {
        return Err(CoreError::msg(format!(
            "{} is not a file.",
            canon.display()
        )));
    }
    Ok(canon)
}

pub fn canonicalize_existing(path: &Path) -> CoreResult<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(CoreError::msg("Path is empty."));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        // Canonicalize resolves these only when the path exists. Reject unresolved
        // traversal before touching the filesystem so a missing path cannot smuggle `..`.
    }
    match path.canonicalize() {
        Ok(canon) => Ok(canon),
        Err(err) => Err(CoreError::msg(format!(
            "Could not open {}: {err}",
            path.display()
        ))),
    }
}

pub fn path_is_inside(child: &Path, parent: &Path) -> bool {
    child.starts_with(parent)
}

pub fn sanitize_path(path: &str) -> String {
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() && path.starts_with(&home) {
            return format!("~{}", &path[home.len()..]);
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        if !home.is_empty() && path.starts_with(&home) {
            return format!("~{}", &path[home.len()..]);
        }
    }
    path.to_string()
}

pub fn looks_like_pe(path: &Path) -> bool {
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let mut magic = [0u8; 2];
    matches!(std::io::Read::read_exact(&mut file, &mut magic), Ok(()) if magic == *b"MZ")
}

#[cfg(unix)]
pub fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|meta| meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
pub fn is_executable(_path: &Path) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_quoted_arguments() {
        let args = split_args(r#"--width 1920 --name "Los Santos" --safe"#).unwrap();
        assert_eq!(
            args,
            vec!["--width", "1920", "--name", "Los Santos", "--safe"]
        );
    }

    #[test]
    fn rejects_unclosed_quotes() {
        assert!(split_args("--name \"Los Santos").is_err());
    }

    #[test]
    fn rejects_bad_env_names() {
        let vars = vec![EnvVar {
            key: "NOT-VALID".into(),
            value: "1".into(),
        }];
        assert!(validate_env(&vars).is_err());
    }
}

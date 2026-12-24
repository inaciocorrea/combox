use crate::config::app_config_dir;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn hash_key(input: &str) -> String {
    let mut hasher = DefaultHasher::new();
    input.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn cache_dir() -> Option<PathBuf> {
    let dir = app_config_dir().join("notif-cache");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn detect_image_ext(path: &Path) -> &'static str {
    let Ok(bytes) = fs::read(path) else {
        return "png";
    };
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "jpg"
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else if bytes.starts_with(b"GIF8") {
        "gif"
    } else {
        "png"
    }
}

fn find_cached(dir: &Path, key: &str) -> Option<PathBuf> {
    for ext in ["jpg", "png", "webp", "gif"] {
        let candidate = dir.join(format!("{key}.{ext}"));
        if candidate.metadata().map(|m| m.len() > 0).unwrap_or(false) {
            return Some(candidate);
        }
    }
    None
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }

    let bytes: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    let mut chunk = [0u8; 4];
    let mut i = 0;

    for &b in &bytes {
        if b == b'=' {
            break;
        }
        chunk[i] = val(b)?;
        i += 1;
        if i == 4 {
            out.push((chunk[0] << 2) | (chunk[1] >> 4));
            out.push((chunk[1] << 4) | (chunk[2] >> 2));
            out.push((chunk[2] << 6) | chunk[3]);
            i = 0;
        }
    }

    if i == 2 {
        out.push((chunk[0] << 2) | (chunk[1] >> 4));
    } else if i == 3 {
        out.push((chunk[0] << 2) | (chunk[1] >> 4));
        out.push((chunk[1] << 4) | (chunk[2] >> 2));
    }

    Some(out)
}

/// Converts a notification icon URI (`data:` or `http(s):`) into a local image file
/// with a real image extension so Windows/macOS/Linux toasts can render the avatar.
pub fn resolve_icon_to_local_file(uri: &str) -> Option<String> {
    let trimmed = uri.trim();
    if trimmed.is_empty() {
        return None;
    }

    let dir = cache_dir()?;
    let key = hash_key(trimmed);

    if let Some(existing) = find_cached(&dir, &key) {
        return Some(existing.to_string_lossy().into_owned());
    }

    if let Some(rest) = trimmed.strip_prefix("data:") {
        let (meta, data) = rest.split_once(',')?;
        if !meta.contains(";base64") {
            return None;
        }
        let ext = if meta.contains("image/jpeg") || meta.contains("image/jpg") {
            "jpg"
        } else if meta.contains("image/webp") {
            "webp"
        } else if meta.contains("image/gif") {
            "gif"
        } else {
            "png"
        };
        let path = dir.join(format!("{key}.{ext}"));
        let bytes = decode_base64(data)?;
        if bytes.is_empty() {
            return None;
        }
        fs::write(&path, bytes).ok()?;
        return Some(path.to_string_lossy().into_owned());
    }

    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        let tmp_path = dir.join(format!("{key}.tmp"));
        let curl_bin = if cfg!(target_os = "windows") {
            "curl.exe"
        } else {
            "curl"
        };
        let mut cmd = Command::new(curl_bin);
        cmd.args(["-sL", "--max-time", "5", "-o"])
            .arg(&tmp_path)
            .arg(trimmed);

        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let status = cmd.status().ok()?;
        if status.success() && tmp_path.metadata().map(|m| m.len() > 0).unwrap_or(false) {
            let ext = detect_image_ext(&tmp_path);
            let final_path = dir.join(format!("{key}.{ext}"));
            let _ = fs::rename(&tmp_path, &final_path);
            if final_path.exists() {
                return Some(final_path.to_string_lossy().into_owned());
            }
        }
        let _ = fs::remove_file(&tmp_path);
    }

    None
}

use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m_adj = m + if m > 2 { -3 } else { 9 };
    let doy = (153 * m_adj + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Parses an iCalendar UTC timestamp (`YYYYMMDDTHHMMSSZ`) into Unix seconds.
fn parse_ics_utc(value: &str) -> Option<i64> {
    let v = value.trim();
    if v.len() < 15 || !v.ends_with('Z') || v.as_bytes().get(8) != Some(&b'T') {
        return None;
    }
    let year: i64 = v[0..4].parse().ok()?;
    let month: i64 = v[4..6].parse().ok()?;
    let day: i64 = v[6..8].parse().ok()?;
    let hour: i64 = v[9..11].parse().ok()?;
    let min: i64 = v[11..13].parse().ok()?;
    let sec: i64 = v[13..15].parse().ok()?;
    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3_600 + min * 60 + sec)
}

/// Checks if any `VEVENT` in the `.ics` payload is active at `now_unix` (UTC).
pub fn is_event_active(ics: &str, now_unix: i64) -> bool {
    let mut in_event = false;
    let mut start: Option<i64> = None;
    let mut end: Option<i64> = None;
    let mut cancelled = false;

    for raw_line in ics.lines() {
        let line = raw_line.trim();
        if line == "BEGIN:VEVENT" {
            in_event = true;
            start = None;
            end = None;
            cancelled = false;
            continue;
        }
        if line == "END:VEVENT" {
            if in_event && !cancelled {
                if let (Some(s), Some(e)) = (start, end) {
                    if now_unix >= s && now_unix < e {
                        return true;
                    }
                }
            }
            in_event = false;
            continue;
        }
        if !in_event {
            continue;
        }

        if line == "STATUS:CANCELLED" {
            cancelled = true;
        } else if let Some(rest) = line.strip_prefix("DTSTART") {
            if let Some((_, val)) = rest.split_once(':') {
                start = parse_ics_utc(val);
            }
        } else if let Some(rest) = line.strip_prefix("DTEND") {
            if let Some((_, val)) = rest.split_once(':') {
                end = parse_ics_utc(val);
            }
        }
    }

    false
}

/// Fetches a private `.ics` feed silently and returns whether a meeting is happening now.
pub fn fetch_is_in_meeting(ics_url: &str) -> Result<bool, String> {
    let trimmed = ics_url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("Invalid .ics URL".to_string());
    }

    let curl_bin = if cfg!(target_os = "windows") {
        "curl.exe"
    } else {
        "curl"
    };
    let mut cmd = Command::new(curl_bin);
    cmd.args(["-sL", "--max-time", "10"]).arg(trimmed);

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("Failed to fetch calendar feed".to_string());
    }

    let body = String::from_utf8_lossy(&output.stdout);
    let now_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    Ok(is_event_active(&body, now_unix))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_ICS: &str = "\
BEGIN:VCALENDAR
BEGIN:VEVENT
DTSTART:20261229T140000Z
DTEND:20261229T150000Z
SUMMARY:Standup
END:VEVENT
BEGIN:VEVENT
DTSTART:20261229T160000Z
DTEND:20261229T170000Z
STATUS:CANCELLED
SUMMARY:Cancelled meeting
END:VEVENT
END:VCALENDAR";

    #[test]
    fn detects_active_and_ignores_cancelled_events() {
        let during_standup = parse_ics_utc("20261229T143000Z").unwrap();
        let after_standup = parse_ics_utc("20261229T150000Z").unwrap();
        let during_cancelled = parse_ics_utc("20261229T163000Z").unwrap();

        assert!(is_event_active(SAMPLE_ICS, during_standup));
        assert!(!is_event_active(SAMPLE_ICS, after_standup));
        assert!(!is_event_active(SAMPLE_ICS, during_cancelled));
    }

    #[test]
    fn rejects_invalid_timestamps() {
        assert_eq!(parse_ics_utc("20261229"), None);
        assert_eq!(parse_ics_utc("20261229T140000"), None);
    }
}

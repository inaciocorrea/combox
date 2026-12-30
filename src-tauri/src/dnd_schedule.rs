use serde::{Deserialize, Serialize};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Scheduled Do Not Disturb configuration (local wall-clock time).
/// Days use `0 = Sun, 1 = Mon, ..., 6 = Sat`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DndSchedule {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_start_time")]
    pub start_time: String,
    #[serde(default = "default_end_time")]
    pub end_time: String,
    #[serde(default = "default_days")]
    pub days: Vec<u8>,
}

fn default_start_time() -> String {
    "22:00".to_string()
}

fn default_end_time() -> String {
    "08:00".to_string()
}

fn default_days() -> Vec<u8> {
    vec![0, 1, 2, 3, 4, 5, 6]
}

impl Default for DndSchedule {
    fn default() -> Self {
        Self {
            enabled: false,
            start_time: default_start_time(),
            end_time: default_end_time(),
            days: default_days(),
        }
    }
}

/// Parses `"HH:MM"` into minutes since midnight (`0..1440`).
pub fn parse_hhmm(value: &str) -> Option<u16> {
    let v = value.trim();
    let (h_str, m_str) = v.split_once(':')?;
    if h_str.len() != 2 || m_str.len() != 2 {
        return None;
    }
    let h: u16 = h_str.parse().ok()?;
    let m: u16 = m_str.parse().ok()?;
    if h >= 24 || m >= 60 {
        return None;
    }
    Some(h * 60 + m)
}

/// Validates and normalizes a `DndSchedule` before saving.
pub fn normalize_schedule(mut schedule: DndSchedule) -> Result<DndSchedule, String> {
    if parse_hhmm(&schedule.start_time).is_none() {
        return Err("Start time must be in HH:MM format (e.g. 22:00).".to_string());
    }
    if parse_hhmm(&schedule.end_time).is_none() {
        return Err("End time must be in HH:MM format (e.g. 08:00).".to_string());
    }
    schedule.start_time = schedule.start_time.trim().to_string();
    schedule.end_time = schedule.end_time.trim().to_string();
    schedule.days.retain(|d| *d <= 6);
    schedule.days.sort_unstable();
    schedule.days.dedup();
    Ok(schedule)
}

/// Checks if the schedule is active for a given local `(weekday, minutes_since_midnight)`.
/// `weekday` uses `0 = Sun .. 6 = Sat`.
pub fn is_schedule_active_at(schedule: &DndSchedule, weekday: u8, now_minutes: u16) -> bool {
    if !schedule.enabled || schedule.days.is_empty() {
        return false;
    }
    let (Some(start), Some(end)) = (
        parse_hhmm(&schedule.start_time),
        parse_hhmm(&schedule.end_time),
    ) else {
        return false;
    };
    if start == end {
        return false;
    }
    if start < end {
        // Same-day window (e.g. 12:00 - 13:00).
        schedule.days.contains(&weekday) && now_minutes >= start && now_minutes < end
    } else {
        // Overnight window (e.g. 22:00 - 08:00).
        let prev_day = (weekday + 6) % 7;
        (schedule.days.contains(&weekday) && now_minutes >= start)
            || (schedule.days.contains(&prev_day) && now_minutes < end)
    }
}

/// Parses `"<weekday 0..6>:<HH>:<MM>"` returned by the OS local time query.
fn parse_local_clock_output(raw: &str) -> Option<(u8, u16)> {
    let mut parts = raw.trim().split(':');
    let day_str = parts.next()?;
    let h_str = parts.next()?;
    let m_str = parts.next()?;
    let weekday: u8 = day_str.parse().ok()?;
    if weekday > 6 {
        return None;
    }
    let mins = parse_hhmm(&format!("{h_str}:{m_str}"))?;
    Some((weekday, mins))
}

/// Returns current local `(weekday 0=Sun..6=Sat, minutes_since_midnight)`.
pub fn current_local_weekday_and_minutes() -> Option<(u8, u16)> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("powershell");
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "([int](Get-Date).DayOfWeek).ToString() + ':' + (Get-Date).ToString('HH:mm')",
        ]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        let output = cmd.output().ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8(output.stdout).ok()?;
        parse_local_clock_output(&text)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let output = Command::new("date").arg("+%w:%H:%M").output().ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8(output.stdout).ok()?;
        parse_local_clock_output(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hhmm_validates_format_and_bounds() {
        assert_eq!(parse_hhmm("00:00"), Some(0));
        assert_eq!(parse_hhmm("08:30"), Some(510));
        assert_eq!(parse_hhmm("23:59"), Some(1439));
        assert_eq!(parse_hhmm("24:00"), None);
        assert_eq!(parse_hhmm("12:60"), None);
        assert_eq!(parse_hhmm("8:30"), None);
        assert_eq!(parse_hhmm("bad"), None);
    }

    #[test]
    fn same_day_schedule_matches_expected_window() {
        let sched = DndSchedule {
            enabled: true,
            start_time: "12:00".to_string(),
            end_time: "13:30".to_string(),
            days: vec![1, 2, 3, 4, 5],
        };
        // Monday 12:00 -> active
        assert!(is_schedule_active_at(&sched, 1, 12 * 60));
        // Monday 13:29 -> active
        assert!(is_schedule_active_at(&sched, 1, 13 * 60 + 29));
        // Monday 13:30 -> inactive (exclusive end)
        assert!(!is_schedule_active_at(&sched, 1, 13 * 60 + 30));
        // Sunday 12:15 -> inactive
        assert!(!is_schedule_active_at(&sched, 0, 12 * 60 + 15));
    }

    #[test]
    fn overnight_schedule_spans_midnight() {
        let sched = DndSchedule {
            enabled: true,
            start_time: "22:00".to_string(),
            end_time: "08:00".to_string(),
            days: vec![1, 2, 3, 4, 5], // Mon-Fri nights
        };
        // Monday 22:30 -> active
        assert!(is_schedule_active_at(&sched, 1, 22 * 60 + 30));
        // Saturday 07:30 (started Friday night) -> active
        assert!(is_schedule_active_at(&sched, 6, 7 * 60 + 30));
        // Saturday 08:00 -> inactive
        assert!(!is_schedule_active_at(&sched, 6, 8 * 60));
        // Monday 07:30 (Sunday was NOT enabled) -> inactive
        assert!(!is_schedule_active_at(&sched, 1, 7 * 60 + 30));
    }

    #[test]
    fn disabled_or_equal_schedule_never_activates() {
        let disabled = DndSchedule {
            enabled: false,
            start_time: "22:00".to_string(),
            end_time: "08:00".to_string(),
            days: vec![0, 1, 2, 3, 4, 5, 6],
        };
        assert!(!is_schedule_active_at(&disabled, 1, 23 * 60));

        let equal = DndSchedule {
            enabled: true,
            start_time: "09:00".to_string(),
            end_time: "09:00".to_string(),
            days: vec![0, 1, 2, 3, 4, 5, 6],
        };
        assert!(!is_schedule_active_at(&equal, 1, 9 * 60));
    }

    #[test]
    fn parse_local_clock_output_works() {
        assert_eq!(parse_local_clock_output("0:22:15\n"), Some((0, 22 * 60 + 15)));
        assert_eq!(parse_local_clock_output("6:08:05"), Some((6, 8 * 60 + 5)));
        assert_eq!(parse_local_clock_output("7:08:05"), None);
    }

    #[test]
    fn normalize_schedule_dedups_and_validates() {
        let res = normalize_schedule(DndSchedule {
            enabled: true,
            start_time: " 22:00 ".to_string(),
            end_time: "08:00".to_string(),
            days: vec![5, 1, 5, 9, 1],
        })
        .expect("should normalize");
        assert_eq!(res.days, vec![1, 5]);
        assert_eq!(res.start_time, "22:00");
        assert!(normalize_schedule(DndSchedule {
            enabled: true,
            start_time: "bad".to_string(),
            end_time: "08:00".to_string(),
            days: vec![1],
        })
        .is_err());
    }
}

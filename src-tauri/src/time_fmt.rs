use chrono::{DateTime, Local, TimeZone};

/// Computes local system timezone string in Z0 / E8 / W8 format.
pub fn local_timezone_code() -> String {
    let offset_secs = Local::now().offset().local_minus_utc();
    format_offset_seconds(offset_secs)
}

pub fn format_offset_seconds(offset_secs: i32) -> String {
    if offset_secs == 0 {
        return "Z0".to_string();
    }
    let dir = if offset_secs > 0 { "E" } else { "W" };
    let abs_mins = offset_secs.abs() / 60;
    let hours = abs_mins / 60;
    let rem_mins = abs_mins % 60;
    if rem_mins == 0 {
        format!("{}{}", dir, hours)
    } else {
        let decimal = (rem_mins as f64) / 60.0;
        let combined = (hours as f64) + decimal;
        let formatted = format!("{:.2}", combined)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
        format!("{}{}", dir, formatted)
    }
}

/// Formats a UTC millisecond timestamp in 24-hour local time using pattern tokens:
/// YYYY, MM, DD, hh, mm, ss, {timezone}
pub fn format_timestamp_ms(ms: i64, pattern: &str) -> String {
    let dt: DateTime<Local> = Local
        .timestamp_millis_opt(ms)
        .single()
        .unwrap_or_else(Local::now);
    let tz = format_offset_seconds(dt.offset().local_minus_utc());
    pattern
        .replace("YYYY", &dt.format("%Y").to_string())
        .replace("MM", &dt.format("%m").to_string())
        .replace("DD", &dt.format("%d").to_string())
        .replace("hh", &dt.format("%H").to_string())
        .replace("mm", &dt.format("%M").to_string())
        .replace("ss", &dt.format("%S").to_string())
        .replace("{timezone}", &tz)
}

pub fn sanitize_filename_segment(input: &str) -> String {
    let invalid = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
    input
        .trim()
        .chars()
        .map(|c| if invalid.contains(&c) || c.is_control() { '_' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Builds `/repo/` archive filename:
/// `{AppName} YYYYMMDD hhmmss {timezone}「备注」.zip` (or without 「」 if note is empty)
pub fn build_archive_filename(app_name: &str, note: &str, ms: i64) -> String {
    let safe_app = sanitize_filename_segment(app_name);
    let safe_time = format_timestamp_ms(ms, "YYYYMMDD hhmmss {timezone}");
    let safe_note = sanitize_filename_segment(note);
    if safe_note.is_empty() {
        format!("{} {}.zip", safe_app, safe_time)
    } else {
        format!("{} {}「{}」.zip", safe_app, safe_time, safe_note)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timezone_codes() {
        assert_eq!(format_offset_seconds(0), "Z0");
        assert_eq!(format_offset_seconds(8 * 3600), "E8");
        assert_eq!(format_offset_seconds(-8 * 3600), "W8");
        assert_eq!(format_offset_seconds(5 * 3600 + 30 * 60), "E5.5");
    }

    #[test]
    fn test_archive_filename() {
        let name = build_archive_filename("Adobe: Photoshop", "升级前/备份", 1764246770000);
        assert!(name.starts_with("Adobe_ Photoshop "));
        assert!(name.contains("「升级前_备份」.zip"));
        assert!(!name.contains('/'));
        assert!(!name.contains(':'));

        let no_note = build_archive_filename("Blender", "", 1764246770000);
        assert!(!no_note.contains('「'));
        assert!(no_note.ends_with(".zip"));
    }
}

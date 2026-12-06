//! Pure time helpers: parse `--at`, format durations, split sessions across days.

use chrono::{DateTime, FixedOffset, TimeDelta, Utc};

/// Formats a length of time as `1h 05m`. Leftover seconds are dropped,
/// and hours keep counting past 24 (a long session shows as `25h 00m`, not days).
pub fn format_duration(duration: TimeDelta) -> String {
    let total_minutes = duration.num_minutes();
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    format!("{hours}h {minutes:02}m")
}

/// Formats a UTC time as local `HH:MM` in the given time zone.
/// The time zone is a parameter so this stays pure and tests don't depend on the computer's zone.
pub fn format_clock(time: DateTime<Utc>, offset: FixedOffset) -> String {
    time.with_timezone(&offset).format("%H:%M").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// A fixed UTC time on a day in Nov 2026, so tests never use the real clock.
    fn utc(day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, day, hour, minute, 0)
            .unwrap()
    }

    /// A time zone that is `hours` ahead of UTC (negative = behind).
    fn offset_hours(hours: i32) -> FixedOffset {
        FixedOffset::east_opt(hours * 3600).unwrap()
    }

    // --- format_duration ---

    #[test]
    fn duration_under_a_minute_shows_zero_minutes() {
        assert_eq!(format_duration(TimeDelta::seconds(59)), "0h 00m");
    }

    #[test]
    fn duration_pads_minutes_to_two_digits() {
        assert_eq!(format_duration(TimeDelta::minutes(65)), "1h 05m");
    }

    #[test]
    fn duration_drops_leftover_seconds() {
        let d = TimeDelta::minutes(65) + TimeDelta::seconds(59);
        assert_eq!(format_duration(d), "1h 05m");
    }

    #[test]
    fn duration_over_a_day_keeps_counting_hours() {
        assert_eq!(format_duration(TimeDelta::hours(25)), "25h 00m");
    }

    // --- format_clock ---

    #[test]
    fn clock_converts_utc_to_the_given_offset() {
        // 08:02 UTC is 09:02 in a zone one hour ahead (like Central Europe in winter).
        assert_eq!(format_clock(utc(30, 8, 2), offset_hours(1)), "09:02");
    }

    #[test]
    fn clock_handles_a_negative_offset() {
        // 08:02 UTC is 03:02 in a zone five hours behind (like New York in winter).
        assert_eq!(format_clock(utc(30, 8, 2), offset_hours(-5)), "03:02");
    }

    #[test]
    fn clock_can_move_to_the_previous_day() {
        // 02:30 UTC on the 30th is still 21:30 on the 29th, five hours behind.
        assert_eq!(format_clock(utc(30, 2, 30), offset_hours(-5)), "21:30");
    }
}

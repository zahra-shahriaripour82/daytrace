//! The data saved in `data.json`: sessions, notes and repos.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Everything daytrace stores. This is exactly the shape of `data.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Data {
    /// File format version, so a future format change can be detected.
    pub version: u32,
    pub sessions: Vec<Session>,
    pub notes: Vec<Note>,
    /// Git repo paths. Unused until milestone 3, but kept so the file format is complete.
    pub repos: Vec<String>,
}

/// One stretch of work on a task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub task: String,
    /// `None` means untagged.
    pub tag: Option<String>,
    pub start: DateTime<Utc>,
    /// `None` means this session is still running.
    pub end: Option<DateTime<Utc>>,
}

/// A short note, optionally linked to the task that was running when it was written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub at: DateTime<Utc>,
    pub text: String,
    pub task: Option<String>,
}

impl Data {
    /// Returns the data for a brand-new user: current version, nothing tracked yet.
    pub fn empty() -> Data {
        Data {
            version: 1,
            sessions: Vec::new(),
            notes: Vec::new(),
            repos: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    // The example file from docs/SPEC.md, so the code and the spec can't drift apart.
    const SPEC_EXAMPLE: &str = r#"{
      "version": 1,
      "sessions": [
        { "task": "slot algorithm", "tag": "booking",
          "start": "2026-11-30T08:02:00Z", "end": "2026-11-30T09:31:00Z" },
        { "task": "store.rs", "tag": "daytrace",
          "start": "2026-11-30T13:10:00Z", "end": null }
      ],
      "notes": [
        { "at": "2026-11-30T09:12:00Z", "text": "stuck on DST gap", "task": "slot algorithm" }
      ],
      "repos": []
    }"#;

    fn utc(hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 30, hour, minute, 0).unwrap()
    }

    #[test]
    fn empty_data_has_version_1_and_no_entries() {
        let data = Data::empty();
        assert_eq!(data.version, 1);
        assert!(data.sessions.is_empty());
        assert!(data.notes.is_empty());
        assert!(data.repos.is_empty());
    }

    #[test]
    fn parses_the_example_file_from_the_spec() {
        let data: Data = serde_json::from_str(SPEC_EXAMPLE).unwrap();
        assert_eq!(data.sessions.len(), 2);
        assert_eq!(data.sessions[0].start, utc(8, 2));
        assert_eq!(data.sessions[0].end, Some(utc(9, 31)));
        assert_eq!(data.sessions[1].end, None);
        assert_eq!(data.notes[0].task, Some("slot algorithm".to_string()));
    }

    #[test]
    fn timestamps_are_written_as_utc_rfc3339() {
        let session = Session {
            task: "slot algorithm".to_string(),
            tag: None,
            start: utc(8, 2),
            end: None,
        };
        let json = serde_json::to_string(&session).unwrap();
        assert!(json.contains("\"2026-11-30T08:02:00Z\""), "got: {json}");
    }

    #[test]
    fn session_without_tag_round_trips_as_none() {
        let json =
            r#"{ "task": "reading", "tag": null, "start": "2026-11-30T08:02:00Z", "end": null }"#;
        let session: Session = serde_json::from_str(json).unwrap();
        assert_eq!(session.tag, None);

        let written = serde_json::to_string(&session).unwrap();
        assert!(written.contains("\"tag\":null"), "got: {written}");
    }

    #[test]
    fn data_round_trips_through_json() {
        let data: Data = serde_json::from_str(SPEC_EXAMPLE).unwrap();
        let json = serde_json::to_string(&data).unwrap();
        let again: Data = serde_json::from_str(&json).unwrap();
        assert_eq!(again, data);
    }
}

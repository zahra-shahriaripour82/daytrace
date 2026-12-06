use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::error::DaytraceError;
use crate::model::Data;

pub fn data_dir() -> Result<PathBuf, DaytraceError> {
    data_dir_from(std::env::var_os("DAYTRACE_DATA_DIR"))
}

fn data_dir_from(override_dir: Option<OsString>) -> Result<PathBuf, DaytraceError> {
    if let Some(dir) = override_dir
        && !dir.is_empty()
    {
        return Ok(PathBuf::from(dir));
    }

    match ProjectDirs::from("", "", "daytrace") {
        Some(dirs) => Ok(dirs.data_dir().to_path_buf()),

        None => Err(DaytraceError::NoDataDir),
    }
}

pub fn data_file(dir: &Path) -> PathBuf {
    dir.join("data.json")
}

pub fn load(dir: &Path) -> Result<Data, DaytraceError> {
    let path = data_file(dir);

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Data::empty()),
        Err(err) => return Err(DaytraceError::Read { path, source: err }),
    };

    match serde_json::from_str(&text) {
        Ok(data) => Ok(data),
        Err(err) => Err(DaytraceError::Parse { path, source: err }),
    }
}

pub fn save(dir: &Path, data: &Data) -> Result<(), DaytraceError> {
    let path = data_file(dir);
    match write_atomically(dir, &path, data) {
        Ok(()) => Ok(()),
        Err(err) => Err(DaytraceError::Write { path, source: err }),
    }
}

fn write_atomically(dir: &Path, path: &Path, data: &Data) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let json = serde_json::to_string_pretty(data)?;

    let temp_path = dir.join("data.json.tmp");
    let mut file = File::create(&temp_path)?;
    file.write_all(json.as_bytes())?;
    file.sync_all()?;

    fs::rename(&temp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Session;
    use chrono::{TimeZone, Utc};
    use tempfile::TempDir;

    fn data_with_one_session(task: &str) -> Data {
        let mut data = Data::empty();
        data.sessions.push(Session {
            task: task.to_string(),
            tag: Some("rust".to_string()),
            start: Utc.with_ymd_and_hms(2026, 11, 30, 8, 2, 0).unwrap(),
            end: None,
        });
        data
    }

    #[test]
    fn save_then_load_returns_the_same_data() {
        let tmp = TempDir::new().unwrap();
        let data = data_with_one_session("store.rs");

        save(tmp.path(), &data).unwrap();
        assert_eq!(load(tmp.path()).unwrap(), data);
    }

    #[test]
    fn save_creates_the_data_directory_if_missing() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path().join("nested").join("daytrace");

        save(&dir, &Data::empty()).unwrap();
        assert!(data_file(&dir).exists());
    }

    #[test]
    fn save_replaces_an_existing_file() {
        let tmp = TempDir::new().unwrap();
        save(tmp.path(), &data_with_one_session("first")).unwrap();

        let second = data_with_one_session("second");
        save(tmp.path(), &second).unwrap();
        assert_eq!(load(tmp.path()).unwrap(), second);
    }

    #[test]
    fn save_leaves_no_temp_file_behind() {
        let tmp = TempDir::new().unwrap();
        save(tmp.path(), &Data::empty()).unwrap();

        let mut names = Vec::new();
        for entry in fs::read_dir(tmp.path()).unwrap() {
            names.push(entry.unwrap().file_name());
        }
        assert_eq!(names, vec![OsString::from("data.json")]);
    }

    #[test]
    fn data_dir_uses_override_when_set() {
        let dir = data_dir_from(Some(OsString::from("/some/test/folder"))).unwrap();
        assert_eq!(dir, PathBuf::from("/some/test/folder"));
    }

    #[test]
    fn data_dir_ignores_empty_override() {
        let with_empty = data_dir_from(Some(OsString::new())).unwrap();
        let without = data_dir_from(None).unwrap();
        assert_eq!(with_empty, without);
    }

    #[test]
    fn data_dir_falls_back_to_os_data_dir() {
        let dir = data_dir_from(None).unwrap();
        assert!(dir.is_absolute(), "got: {}", dir.display());
    }

    #[test]
    fn load_returns_empty_data_when_file_is_missing() {
        let tmp = TempDir::new().unwrap();
        assert_eq!(load(tmp.path()).unwrap(), Data::empty());
    }

    #[test]
    fn load_returns_empty_data_when_directory_is_missing() {
        let tmp = TempDir::new().unwrap();
        let missing = tmp.path().join("not-created-yet");
        assert_eq!(load(&missing).unwrap(), Data::empty());
    }

    #[test]
    fn load_fails_with_path_in_message_when_file_is_corrupt() {
        let tmp = TempDir::new().unwrap();
        let path = data_file(tmp.path());
        fs::write(&path, "{ this is not json").unwrap();

        let message = load(tmp.path()).unwrap_err().to_string();
        assert!(
            message.contains(&path.display().to_string()),
            "got: {message}"
        );
        assert!(
            message.contains("isn't valid daytrace data"),
            "got: {message}"
        );
    }

    #[test]
    fn load_does_not_modify_a_corrupt_file() {
        let tmp = TempDir::new().unwrap();
        let path = data_file(tmp.path());
        let corrupt = "{ this is not json";
        fs::write(&path, corrupt).unwrap();

        assert!(load(tmp.path()).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), corrupt);
    }
}

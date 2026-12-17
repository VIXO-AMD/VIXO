//! Zips: the settings in one file (export, import) and the logs for a bug report.

use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

/// The files of a settings zip, by their path under the package's folder.
pub const SETTINGS_FILES: [&str; 4] = ["options.ini", "bindings.ini", "launcher.ini", "data/7952987A/settings.ini"];

fn stamp(with_time: bool) -> String {
    let now = chrono::Local::now();
    now.format(if with_time { "%Y%m%d-%H%M%S" } else { "%Y%m%d" }).to_string()
}

fn zip_options() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)
}

/// The name a settings zip is offered under.
pub fn default_export_name() -> String {
    format!("Americas-settings-{}.zip", stamp(false))
}

/// Every setting in one zip. Returns how many files went in.
pub fn export_settings(root: &Path, zip_path: &Path) -> Result<usize, String> {
    let file = fs::File::create(zip_path).map_err(|e| format!("{}: {e}", zip_path.display()))?;
    let mut zip = ZipWriter::new(file);
    let mut count = 0;
    for name in SETTINGS_FILES {
        let Ok(bytes) = fs::read(root.join(name)) else { continue };
        zip.start_file(name, zip_options()).map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
        count += 1;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(count)
}

fn open(zip_path: &Path) -> Result<ZipArchive<fs::File>, String> {
    let file = fs::File::open(zip_path).map_err(|e| format!("{}: {e}", zip_path.display()))?;
    ZipArchive::new(file).map_err(|e| format!("not a zip: {e}"))
}

/// The package file an entry of a settings zip stands for; anything else in the zip is not ours.
fn known(entry_name: &str) -> Option<&'static str> {
    let name = entry_name.replace('\\', "/");
    SETTINGS_FILES.into_iter().find(|f| f.eq_ignore_ascii_case(&name))
}

/// How many settings files a zip holds.
pub fn inspect_settings_zip(zip_path: &Path) -> Result<usize, String> {
    let mut zip = open(zip_path)?;
    let mut count = 0;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if known(entry.name()).is_some() {
            count += 1;
        }
    }
    Ok(count)
}

#[derive(Debug, serde::Serialize)]
pub struct Imported {
    pub count: usize,
    /// The copy of the settings from before the import.
    pub backup: String,
}

/// Puts a settings zip back. The current settings are zipped next to the launcher first. Files go
/// only to the places of the four known settings files, whatever the zip's entries are called.
pub fn import_settings(root: &Path, zip_path: &Path) -> Result<Imported, String> {
    let mut zip = open(zip_path)?;
    let mut wanted = Vec::new();
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if let Some(target) = known(entry.name()) {
            wanted.push((i, target));
        }
    }
    if wanted.is_empty() {
        return Err("there are no Americas settings in this zip".into());
    }
    let backup = root.join(format!("settings-before-import-{}.zip", stamp(true)));
    export_settings(root, &backup)?;
    for (i, target) in &wanted {
        let mut bytes = Vec::new();
        zip.by_index(*i).map_err(|e| e.to_string())?.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        let to = root.join(target);
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(Imported { count: wanted.len(), backup: backup.display().to_string() })
}

/// The Windows user name taken out of a path in a log.
pub fn redact(text: &str, user: &str) -> String {
    if user.is_empty() {
        return text.to_owned();
    }
    text.replace(&format!("\\Users\\{user}"), "\\Users\\<user>").replace(&format!("/Users/{user}"), "/Users/<user>")
}

fn walk(dir: &Path, wanted: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    for item in read.flatten() {
        let path = item.path();
        if path.is_dir() {
            walk(&path, wanted, out);
        } else if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| wanted.iter().any(|w| w.eq_ignore_ascii_case(n))) {
            out.push(path);
        }
    }
}

/// logs\*.log, options.ini and the game's settings.ini and crashes.log in one zip next to the launcher,
/// the Windows user name taken out. `None` when there is nothing to put in it yet.
pub fn zip_logs(root: &Path, user: &str) -> Result<Option<PathBuf>, String> {
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(read) = fs::read_dir(root.join("logs")) {
        files.extend(read.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("log"))));
    }
    let options = root.join("options.ini");
    if options.is_file() {
        files.push(options);
    }
    walk(&root.join("data"), &["settings.ini", "crashes.log"], &mut files);
    if files.is_empty() {
        return Ok(None);
    }
    let made = root.join(format!("larp-logs-{}.zip", stamp(true)));
    let mut zip = ZipWriter::new(fs::File::create(&made).map_err(|e| format!("{}: {e}", made.display()))?);
    let mut used: Vec<String> = Vec::new();
    for path in &files {
        let mut name = path.file_name().unwrap().to_string_lossy().into_owned();
        if used.contains(&name) {
            // Two files of one name (settings.ini of two profiles): the folder's name tells them apart.
            let folder = path.parent().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            name = format!("{folder}_{name}");
        }
        used.push(name.clone());
        let text = redact(&String::from_utf8_lossy(&fs::read(path).map_err(|e| e.to_string())?), user);
        zip.start_file(name, zip_options()).map_err(|e| e.to_string())?;
        zip.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(Some(made))
}



#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, name: &str, text: &str) {
        let p = root.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }

    fn names(zip_path: &Path) -> Vec<String> {
        let mut z = open(zip_path).unwrap();
        let mut v: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().to_owned()).collect();
        v.sort();
        v
    }

    #[test]
    fn export_and_import_round_trip() {
        let a = tempfile::tempdir().unwrap();
        put(a.path(), "options.ini", "wave_lanes = 32\r\n");
        put(a.path(), "data/7952987A/settings.ini", "[picture]\r\nlanguage = de\r\n");
        put(a.path(), "saves/slot1.sav", "do not export");
        let zip_path = a.path().join("out.zip");
        assert_eq!(export_settings(a.path(), &zip_path).unwrap(), 2);
        assert_eq!(names(&zip_path), ["data/7952987A/settings.ini", "options.ini"]);

        let b = tempfile::tempdir().unwrap();
        put(b.path(), "options.ini", "wave_lanes = 64\r\n");
        assert_eq!(inspect_settings_zip(&zip_path).unwrap(), 2);
        let done = import_settings(b.path(), &zip_path).unwrap();
        assert_eq!(done.count, 2);
        assert_eq!(fs::read_to_string(b.path().join("options.ini")).unwrap(), "wave_lanes = 32\r\n");
        assert_eq!(fs::read_to_string(b.path().join("data/7952987A/settings.ini")).unwrap(), "[picture]\r\nlanguage = de\r\n");
        // the copy from before holds what was there
        let before = PathBuf::from(&done.backup);
        assert!(before.is_file());
        let mut z = open(&before).unwrap();
        let mut old = String::new();
        z.by_name("options.ini").unwrap().read_to_string(&mut old).unwrap();
        assert_eq!(old, "wave_lanes = 64\r\n");
    }

    #[test]
    fn a_zip_cannot_write_outside_the_known_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("pkg");
        fs::create_dir_all(&root).unwrap();
        let zip_path = dir.path().join("evil.zip");
        let mut z = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        for name in ["../escaped.txt", "series-x.cmd", "OPTIONS.INI", "data\\7952987A\\settings.ini"] {
            z.start_file(name, zip_options()).unwrap();
            z.write_all(b"x = 1").unwrap();
        }
        z.finish().unwrap();
        let done = import_settings(&root, &zip_path).unwrap();
        assert_eq!(done.count, 2);
        assert!(!dir.path().join("escaped.txt").exists());
        assert!(!root.join("series-x.cmd").exists());
        assert!(root.join("options.ini").is_file());
        assert!(root.join("data/7952987A/settings.ini").is_file());
    }

    #[test]
    fn a_zip_without_settings_or_not_a_zip_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let not_zip = dir.path().join("a.zip");
        fs::write(&not_zip, "hello").unwrap();
        assert!(import_settings(dir.path(), &not_zip).is_err());
        let empty = dir.path().join("b.zip");
        let mut z = ZipWriter::new(fs::File::create(&empty).unwrap());
        z.start_file("readme.txt", zip_options()).unwrap();
        z.finish().unwrap();
        assert_eq!(inspect_settings_zip(&empty).unwrap(), 0);
        assert!(import_settings(dir.path(), &empty).unwrap_err().contains("no Americas settings"));
    }

    #[test]
    fn logs_lose_the_user_name() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(zip_logs(dir.path(), "ann").unwrap(), None);
        put(dir.path(), "logs/play.log", "at C:\\Users\\ann\\game and /Users/ann/x");
        put(dir.path(), "logs/system.log", "ok");
        put(dir.path(), "logs/notes.txt", "not a log");
        put(dir.path(), "options.ini", "a = 1");
        put(dir.path(), "data/7952987A/settings.ini", "b = 2");
        put(dir.path(), "data/other/settings.ini", "c = 3");
        put(dir.path(), "data/crashes.log", "boom");
        let made = zip_logs(dir.path(), "ann").unwrap().unwrap();
        let all = names(&made);
        assert!(all.contains(&"play.log".to_owned()) && all.contains(&"options.ini".to_owned()) && all.contains(&"crashes.log".to_owned()));
        assert!(!all.contains(&"notes.txt".to_owned()));
        assert_eq!(all.iter().filter(|n| n.ends_with("settings.ini")).count(), 2);
        let mut z = open(&made).unwrap();
        let mut text = String::new();
        z.by_name("play.log").unwrap().read_to_string(&mut text).unwrap();
        assert_eq!(text, "at C:\\Users\\<user>\\game and /Users/<user>/x");
    }

    #[test]
    fn an_empty_user_name_changes_nothing() {
        assert_eq!(redact("C:\\Users\\x", ""), "C:\\Users\\x");
    }
}

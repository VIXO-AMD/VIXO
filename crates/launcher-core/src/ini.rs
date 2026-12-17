//! The package's text files: options.ini, the game's settings.ini, bindings.ini.
//! Single `key = value` lines are read and replaced; every other line (comments, sections) stays.

use std::{collections::HashMap, fs, path::Path};

/// All lines of a text file (a byte-order mark taken off); no file is no lines.
pub fn read_lines(path: &Path) -> Vec<String> {
    let Ok(bytes) = fs::read(path) else { return Vec::new() };
    let text = decode(&bytes);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    text.lines().map(str::to_owned).collect()
}

/// UTF-8, UTF-16 with its mark, or else the system's code page: Windows PowerShell 5 (configure.cmd)
/// and old editors write that, and a folder with non-Latin letters must survive it.
fn decode(bytes: &[u8]) -> String {
    if let Some(wide) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = wide.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => from_code_page(bytes),
    }
}

#[cfg(windows)]
fn from_code_page(bytes: &[u8]) -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn MultiByteToWideChar(page: u32, flags: u32, from: *const u8, len: i32, to: *mut u16, room: i32) -> i32;
    }
    let len = i32::try_from(bytes.len()).unwrap_or(0);
    let mut wide = vec![0u16; bytes.len()];
    // SAFETY: both buffers are as long as said; a code page never needs more units than bytes.
    let n = unsafe { MultiByteToWideChar(0, 0, bytes.as_ptr(), len, wide.as_mut_ptr(), len) };
    String::from_utf16_lossy(&wide[..n.max(0) as usize])
}
#[cfg(not(windows))]
fn from_code_page(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Writes the lines as UTF-8 without a byte-order mark (larp 4.5 took one for a wrong binding), CRLF.
pub fn write_lines(path: &Path, lines: &[String]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut text = lines.join("\r\n");
    if !lines.is_empty() {
        text.push_str("\r\n");
    }
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The key of a `key = value` line (any case), if it is one.
fn key_of(line: &str) -> Option<&str> {
    line.split_once('=').map(|(k, _)| k.trim())
}

fn find_key(lines: &[String], key: &str) -> Option<usize> {
    lines.iter().position(|l| key_of(l).is_some_and(|k| k.eq_ignore_ascii_case(key)))
}

/// options.ini: `;` or `#` starts a comment, keys and values in lower case.
pub fn parse_options(lines: &[String]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in lines {
        let code = line.split([';', '#']).next().unwrap_or("").trim();
        if let Some((k, v)) = code.split_once('=') {
            out.insert(k.trim().to_lowercase(), v.trim().to_lowercase());
        }
    }
    out
}

/// The game's settings.ini: `;` starts a comment, sections are skipped, values keep their case.
pub fn parse_settings(lines: &[String]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in lines {
        let code = line.split(';').next().unwrap_or("").trim();
        if code.is_empty() || code.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = code.split_once('=') {
            out.insert(k.trim().to_lowercase(), v.trim().to_owned());
        }
    }
    out
}

/// A name or a value that can be written on one line without changing what the file means.
pub fn plain(text: &str) -> bool {
    !text.contains(['\r', '\n', ';', '#'])
}

fn check(pairs: &[(String, String)]) -> Result<(), String> {
    for (k, v) in pairs {
        let key_ok = !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !key_ok || !plain(v) {
            return Err(format!("not a setting: {k} = {v}"));
        }
    }
    Ok(())
}

/// options.ini: a changed value replaces its line, a new key goes to the end.
pub fn set_options(lines: &mut Vec<String>, pairs: &[(String, String)]) -> Result<(), String> {
    check(pairs)?;
    for (k, v) in pairs {
        let line = format!("{k} = {v}");
        match find_key(lines, k) {
            Some(at) => lines[at] = line,
            None => lines.push(line),
        }
    }
    Ok(())
}

/// The game's settings.ini: like options.ini, but a new key goes under `[picture]`, where the game puts them.
pub fn set_settings(lines: &mut Vec<String>, pairs: &[(String, String)]) -> Result<(), String> {
    check(pairs)?;
    if lines.is_empty() {
        lines.push("[picture]".into());
    }
    for (k, v) in pairs {
        let line = format!("{k} = {v}");
        if let Some(at) = find_key(lines, k) {
            lines[at] = line;
            continue;
        }
        match lines.iter().position(|l| l.trim().eq_ignore_ascii_case("[picture]")) {
            Some(section) => lines.insert(section + 1, line),
            None => {
                lines.insert(0, line);
                lines.insert(0, "[picture]".into());
            }
        }
    }
    Ok(())
}

/// The gamepad buttons that keys can press, in the order the launcher shows them.
pub const BINDING_NAMES: [&str; 24] = [
    "MoveUp", "MoveDown", "MoveLeft", "MoveRight", "RT", "LT", "A", "B", "X", "Y", "LB", "RB", "LS", "RS", "Menu",
    "View", "DpadUp", "DpadDown", "DpadLeft", "DpadRight", "LookUp", "LookDown", "LookLeft", "LookRight",
];

/// Letters, digits, Space, Enter, Esc, Tab, Shift, Ctrl, Alt, Backspace, the arrows, Mouse1 to Mouse5.
pub fn valid_key(name: &str) -> bool {
    use std::sync::OnceLock;
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"(?i)^([A-Za-z0-9]|Space|Enter|Esc|Tab|Shift|Ctrl|Alt|Backspace|Up|Down|Left|Right|Mouse[1-5])$")
            .unwrap()
    })
    .is_match(name)
}

/// What bindings.ini says for each button (a `#` starts a comment).
pub fn read_bindings(lines: &[String]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for name in BINDING_NAMES {
        if let Some(at) = find_key(lines, name) {
            let value = lines[at].split_once('=').map_or("", |(_, v)| v);
            out.insert(name.to_owned(), value.split('#').next().unwrap_or("").trim().to_owned());
        }
    }
    out
}

/// A button with a key that does not exist.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct BadKey {
    pub button: String,
    pub keys: Vec<String>,
}

/// Puts the keys typed for each button into the lines of bindings.ini. An empty box leaves no line
/// (an empty binding is no key at all). Nothing is changed when a key is wrong.
pub fn set_bindings(lines: &mut Vec<String>, boxes: &[(String, String)]) -> Result<(), BadKey> {
    let mut next = lines.clone();
    for (button, text) in boxes {
        if !BINDING_NAMES.contains(&button.as_str()) {
            continue;
        }
        let keys: Vec<&str> = text.split(',').map(str::trim).filter(|k| !k.is_empty()).collect();
        let bad: Vec<String> = keys.iter().filter(|k| !valid_key(k)).map(|k| (*k).to_owned()).collect();
        if !bad.is_empty() {
            return Err(BadKey { button: button.clone(), keys: bad });
        }
        let at = find_key(&next, button);
        if keys.is_empty() {
            if let Some(at) = at {
                next.remove(at);
            }
            continue;
        }
        let line = format!("{button} = {}", keys.join(", "));
        match at {
            Some(at) => next[at] = line,
            None => next.push(line),
        }
    }
    *lines = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Vec<String> {
        text.lines().map(str::to_owned).collect()
    }

    #[test]
    fn options_are_read_in_lower_case_without_comments() {
        let o = parse_options(&v("; hello\nPipeline_Wait = 8 ; smoother\n# x\nfoo\n\nxess_fg=2"));
        assert_eq!(o["pipeline_wait"], "8");
        assert_eq!(o["xess_fg"], "2");
        assert_eq!(o.len(), 2);
    }

    #[test]
    fn settings_keep_the_case_of_values_and_skip_sections() {
        let o = parse_settings(&v("[picture]\nresolution = 2560x1440\nlanguage = zh-CN ; note"));
        assert_eq!(o["language"], "zh-CN");
        assert_eq!(o["resolution"], "2560x1440");
        assert_eq!(o.len(), 2);
    }

    #[test]
    fn options_replace_a_line_and_keep_the_rest() {
        let mut l = v("; my notes\nwave_lanes = default\nFG_PROXY = off\n");
        set_options(&mut l, &[("wave_lanes".into(), "32".into()), ("fg_proxy".into(), "on".into()), ("prompts".into(), "keys".into())])
            .unwrap();
        assert_eq!(l, v("; my notes\nwave_lanes = 32\nfg_proxy = on\nprompts = keys"));
    }

    #[test]
    fn settings_get_a_new_key_under_picture() {
        let mut l = v("[audio]\nvolume = 5\n[picture]\nresolution = default");
        set_settings(&mut l, &[("borderless".into(), "on".into()), ("resolution".into(), "1920x1080".into())]).unwrap();
        assert_eq!(l, v("[audio]\nvolume = 5\n[picture]\nborderless = on\nresolution = 1920x1080"));
        let mut empty = Vec::new();
        set_settings(&mut empty, &[("language".into(), "de".into())]).unwrap();
        assert_eq!(empty, v("[picture]\nlanguage = de"));
        let mut other = v("[audio]\nvolume = 5");
        set_settings(&mut other, &[("language".into(), "de".into())]).unwrap();
        assert_eq!(other, v("[picture]\nlanguage = de\n[audio]\nvolume = 5"));
    }

    #[test]
    fn a_value_cannot_break_the_file() {
        let mut l = Vec::new();
        assert!(set_options(&mut l, &[("a".into(), "1\nevil = 2".into())]).is_err());
        assert!(set_options(&mut l, &[("a b".into(), "1".into())]).is_err());
        assert!(l.is_empty());
    }

    #[test]
    fn bindings_are_read_and_written() {
        let mut l = v("# keys\nMoveUp = W, Up # forward\nA = Space");
        let b = read_bindings(&l);
        assert_eq!(b["MoveUp"], "W, Up");
        assert_eq!(b["A"], "Space");
        set_bindings(&mut l, &[("MoveUp".into(), " w ,, Mouse4 ".into()), ("A".into(), "".into()), ("B".into(), "E".into())]).unwrap();
        assert_eq!(l, v("# keys\nMoveUp = w, Mouse4\nB = E"));
    }

    #[test]
    fn a_wrong_key_changes_nothing() {
        let mut l = v("A = Space");
        let e = set_bindings(&mut l, &[("A".into(), "Q".into()), ("B".into(), "F13, Mouse9".into())]).unwrap_err();
        assert_eq!(e, BadKey { button: "B".into(), keys: vec!["F13".into(), "Mouse9".into()] });
        assert_eq!(l, v("A = Space"));
    }

    #[test]
    fn no_file_no_bom_and_crlf() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("deep/x.ini");
        assert!(read_lines(&p).is_empty());
        write_lines(&p, &v("a = 1\nb = 2")).unwrap();
        let bytes = fs::read(&p).unwrap();
        assert_eq!(bytes, b"a = 1\r\nb = 2\r\n");
        let mut with_bom = vec![0xEF, 0xBB, 0xBF];
        with_bom.extend_from_slice(b"a = 1\r\n");
        fs::write(&p, with_bom).unwrap();
        assert_eq!(read_lines(&p), v("a = 1"));
    }
}

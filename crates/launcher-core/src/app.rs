//! The launcher's state in the package's folder: what the files say now, and saving what was chosen.

use crate::{hw::Hardware, ini};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::{Path, PathBuf}};

pub const GAME_EXE: &str = "game_scarlett_master.exe";

/// The languages the launcher's window can be in (its own setting, not the
/// game's): the tags `i18n.js` holds a dictionary for.
pub const LANGS: [&str; 2] = ["en", "ru"];

/// The colour themes the F10 menu's own `panel_theme` choices are named as
/// (`larp_gpu::overlay::THEME_NAMES`): the game's overlay panel, which the
/// launcher's Settings dialog also picks (`save_panel_theme`).
pub const THEMES: [&str; 6] = ["default", "midnight", "amethyst", "forest", "ember", "glacier"];

/// The colours the launcher's banner — the picture behind the `larp-amd`
/// title on its Start page — can take, `random` a new one each start: the
/// `banner` line of launcher.ini.
pub const BANNERS: [&str; 9] = ["random", "green", "red", "blue", "violet", "orange", "magenta", "cyan", "gold"];

/// The game's settings.ini, the file F10 writes.
pub fn settings_path(root: &Path) -> PathBuf {
    root.join("data").join("7952987A").join("settings.ini")
}

/// The marker file at the root of a larp source tree, as the engine's own rule reads it
/// (`larp_core::policy`): a package folder inside one is never used.
const ROOT_MARKER: &str = ".larp-root";

/// The small files that say where the game is and how it is started, carried over when a package
/// moves out of the repository, so that a start from inside one is not a first run again.
const MOVED_FILES: [&str; 4] = ["game-dir.txt", "launcher.ini", "options.ini", "bindings.ini"];

/// The package's folder: `--root` if given; else the parent of the `bin` folder the program sits in,
/// or the program's own folder when it is not in one. A folder inside a larp source tree is never
/// returned: the package's `cache\` and `data\` hold game-derived data, which the engine refuses
/// to write into the repository — a program run straight out of the repository (as
/// `target\release\vixo.exe`) takes its package from beside the tree instead ([`beside_tree`]:
/// `X:\larp-amd` → `X:\larp-amd-package`, the same drive it was started on), its small files
/// carried over ([`MOVED_FILES`]); the user's own folders only when that one cannot be made
/// ([`outside_larp_root`]).
pub fn find_root(given: Option<PathBuf>, exe_dir: &Path) -> PathBuf {
    find_root_with(None, given, exe_dir)
}

/// [`find_root`] with the folder beside the tree named (tests pass one of their own).
fn find_root_with(beside: Option<&Path>, given: Option<PathBuf>, exe_dir: &Path) -> PathBuf {
    let root = match given {
        Some(root) => root,
        None => {
            let in_bin = exe_dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin"));
            match exe_dir.parent() {
                Some(parent) if in_bin => parent.to_path_buf(),
                _ => exe_dir.to_path_buf(),
            }
        }
    };
    let Some(tree) = larp_tree_of(&root) else { return root };
    // beside the tree when that folder can be made, else the user's own
    let safe = beside.map(Path::to_path_buf).or_else(|| beside_tree(&tree));
    let safe = safe.filter(|p| fs::create_dir_all(p).is_ok()).or_else(outside_larp_root);
    let Some(safe) = safe else { return root };
    // only what is not there yet: a file the moved package made its own is never run over
    for name in MOVED_FILES {
        let to = safe.join(name);
        if !to.is_file() {
            let _ = fs::copy(root.join(name), &to);
        }
    }
    safe.to_path_buf()
}

/// The larp source tree `path` lies inside, if any: the tree this program was built from when it
/// holds `path`, else the nearest ancestor holding the repository's marker file — the two rules
/// the engine itself enforces on the folders it writes game-derived data into
/// (`larp_core::policy`).
fn larp_tree_of(path: &Path) -> Option<PathBuf> {
    let resolved = fs::canonicalize(path).ok()?;
    // crates/launcher-core -> workspace root
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    if let Ok(built) = fs::canonicalize(&built) {
        if built.join(ROOT_MARKER).is_file() && resolved.starts_with(&built) {
            return Some(built);
        }
    }
    resolved.ancestors().find(|a| a.join(ROOT_MARKER).is_file()).map(Path::to_path_buf)
}

/// A package folder for a tree: beside it, on the drive the checkout is on
/// (`X:\larp-amd` → `X:\larp-amd-package`), so a start from inside the
/// repository keeps its cache, data and logs on the same drive.
fn beside_tree(tree: &Path) -> Option<PathBuf> {
    let name = tree.file_name()?;
    tree.parent().map(|p| p.join(format!("{}-package", name.to_string_lossy())))
}

/// A package folder outside the repository, for a program whose own folder is inside one: the
/// user's local application data, as larp's own cache defaults are (`larp_core::config`).
fn outside_larp_root() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")));
    base.map(|base| base.join("larp").join("package"))
}

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub root: String,
    pub hw: Hardware,
    /// No launcher.ini yet: the recommendation is chosen for the first start.
    pub first_run: bool,
    /// `x` (Series X) or `s` (Series S).
    pub console: String,
    pub game_dir: String,
    pub game_dir_ok: bool,
    /// options.ini: lower-case keys and values.
    pub options: HashMap<String, String>,
    /// The game's settings.ini: lower-case keys.
    pub settings: HashMap<String, String>,
    pub bindings: HashMap<String, String>,
    /// The launcher's own, from launcher.ini: the language of its window
    /// (`LANGS`) and the colour of its banner (`BANNERS`).
    pub lang: String,
    pub banner: String,
}

/// The folder in game-dir.txt, and whether the game is in it.
pub fn game_dir(root: &Path) -> (String, bool) {
    let dir = ini::read_lines(&root.join("game-dir.txt")).into_iter().next().unwrap_or_default().trim().to_owned();
    let ok = !dir.is_empty() && Path::new(&dir).join(GAME_EXE).is_file();
    (dir, ok)
}

/// Finds the folder with the game from what the user picked: the folder itself, the .exe file itself, a folder
/// above it (or beside it) up to three levels down, or one of the two folders above (a pick of `Binaries` when the game
/// sits in its parent). Several finds: the shallowest.
pub fn find_game_dir(picked: &Path) -> Result<PathBuf, String> {
    let is_exe = |p: &Path| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(GAME_EXE));
    if picked.is_file() {
        return if is_exe(picked) {
            picked.parent().map(Path::to_path_buf).ok_or_else(|| "that file has no folder".to_owned())
        } else {
            Err(format!("That file is not {GAME_EXE}."))
        };
    }
    if !picked.is_dir() {
        return Err(format!("There is no such folder: {}", picked.display()));
    }
    let has = |d: &Path| d.join(GAME_EXE).is_file();
    if has(picked) {
        return Ok(picked.to_path_buf());
    }
    // down: breadth first, three levels, so a pick of "D:\\Games" finds D:\\Games\\GTA6
    let mut level = vec![picked.to_path_buf()];
    for _ in 0..3 {
        let mut next = Vec::new();
        for dir in &level {
            let Ok(read) = fs::read_dir(dir) else { continue };
            let mut subs: Vec<PathBuf> = read.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            subs.sort();
            for sub in subs {
                if has(&sub) {
                    return Ok(sub);
                }
                next.push(sub);
            }
        }
        if next.len() > 4000 {
            break;
        }
        level = next;
    }
    // up: the folder was picked too deep
    for up in picked.ancestors().skip(1).take(2) {
        if has(up) {
            return Ok(up.to_path_buf());
        }
    }
    Err(format!("There is no {GAME_EXE} in that folder, nor in the folders inside it (three levels). Pick the folder where {GAME_EXE} is, or pick the .exe itself."))
}

/// A path as Explorer and the scripts write it: without the `\\?\` that canonicalize adds.
fn plain_path(p: &Path) -> String {
    let s = p.display().to_string();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else {
        s.strip_prefix(r"\\?\").unwrap_or(&s).to_owned()
    }
}

/// Names the game's folder in game-dir.txt. `dir` is what the user picked: a folder or the .exe (see `find_game_dir`).
pub fn set_game_dir(root: &Path, dir: &str) -> Result<String, String> {
    let picked = PathBuf::from(dir.trim().trim_matches('"'));
    let found = find_game_dir(&picked)?;
    let plain = plain_path(&fs::canonicalize(&found).unwrap_or(found));
    ini::write_lines(&root.join("game-dir.txt"), std::slice::from_ref(&plain))?;
    Ok(plain)
}

/// The launcher's own two lines of launcher.ini (`lang` and `banner`, after
/// the console line), a value it does not hold back at its default.
fn ui_pairs(lines: &[String]) -> (String, String) {
    let ui = ini::parse_options(lines);
    let held = |key: &str, list: &[&str]| ui.get(key).map(String::as_str).filter(|v| list.contains(v));
    let lang = held("lang", &LANGS).unwrap_or("en").to_owned();
    let banner = held("banner", &BANNERS).unwrap_or("random").to_owned();
    (lang, banner)
}

/// The lines of launcher.ini as it is saved: the console, then the
/// launcher's own two.
fn ui_file(console: &str, lang: &str, banner: &str) -> Vec<String> {
    vec![console.to_owned(), format!("lang = {lang}"), format!("banner = {banner}")]
}

pub fn snapshot(root: &Path, hw: Hardware) -> Snapshot {
    let state = ini::read_lines(&root.join("launcher.ini"));
    let first_run = !root.join("launcher.ini").exists();
    let console = match state.first().map(|l| l.trim()) {
        Some(c @ ("x" | "s")) if !first_run => c.to_owned(),
        _ => "x".to_owned(),
    };
    let (game_dir, game_dir_ok) = game_dir(root);
    let (lang, banner) = ui_pairs(&state);
    Snapshot {
        root: root.display().to_string(),
        hw,
        first_run,
        console,
        game_dir,
        game_dir_ok,
        options: ini::parse_options(&ini::read_lines(&root.join("options.ini"))),
        settings: ini::parse_settings(&ini::read_lines(&settings_path(root))),
        bindings: ini::read_bindings(&ini::read_lines(&root.join("bindings.ini"))),
        lang,
        banner,
    }
}

/// What the window sends to be saved. Pairs, in the order they should be written.
#[derive(Debug, Deserialize)]
pub struct SavePayload {
    pub console: String,
    /// options.ini
    pub options: Vec<(String, String)>,
    /// The game's settings.ini
    pub settings: Vec<(String, String)>,
    /// Button name and the keys typed for it.
    pub bindings: Vec<(String, String)>,
}

#[derive(Debug, Serialize)]
pub struct SaveResult {
    /// A wrong key in the controls; everything else was saved.
    pub bad_key: Option<ini::BadKey>,
}

pub fn save(root: &Path, p: &SavePayload) -> Result<SaveResult, String> {
    if p.console != "x" && p.console != "s" {
        return Err(format!("not a console: {}", p.console));
    }
    // Keys first: no bindings.ini and nothing typed leaves larp its defaults (an empty file would unbind every key).
    let bind_path = root.join("bindings.ini");
    let mut bad_key = None;
    if bind_path.exists() || p.bindings.iter().any(|(_, k)| !k.trim().is_empty()) {
        let mut lines = ini::read_lines(&bind_path);
        match ini::set_bindings(&mut lines, &p.bindings) {
            Ok(()) => ini::write_lines(&bind_path, &lines)?,
            Err(bad) => bad_key = Some(bad),
        }
    }
    let opt_path = root.join("options.ini");
    let mut lines = ini::read_lines(&opt_path);
    ini::set_options(&mut lines, &p.options)?;
    // options.ini no longer fixes what the game's settings hold (it would win over F10 and the launcher).
    let release = [("frame_rate", "default"), ("darner_mouse", "default"), ("antilag2", "menu")];
    let release: Vec<(String, String)> = release.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect();
    ini::set_options(&mut lines, &release)?;
    ini::write_lines(&opt_path, &lines)?;

    let set_path = settings_path(root);
    let mut lines = ini::read_lines(&set_path);
    ini::set_settings(&mut lines, &p.settings)?;
    ini::write_lines(&set_path, &lines)?;

    // launcher.ini keeps the launcher's own two lines (the language and the
    // banner's colour) beside the console line.
    let (lang, banner) = ui_pairs(&ini::read_lines(&root.join("launcher.ini")));
    ini::write_lines(&root.join("launcher.ini"), &ui_file(&p.console, &lang, &banner))?;
    Ok(SaveResult { bad_key })
}

/// Saves the launcher's own settings: the language of its window and the
/// colour of its banner, into launcher.ini with the console line kept as it
/// is (a file not there yet gets the Series X console).
pub fn save_ui(root: &Path, lang: &str, banner: &str) -> Result<(), String> {
    if !LANGS.contains(&lang) || !BANNERS.contains(&banner) {
        return Err(format!("not a launcher setting: {lang}, {banner}"));
    }
    let state = ini::read_lines(&root.join("launcher.ini"));
    let console = match state.first().map(|l| l.trim()) {
        Some(c @ ("x" | "s")) => c.to_owned(),
        _ => "x".to_owned(),
    };
    ini::write_lines(&root.join("launcher.ini"), &ui_file(&console, lang, banner))
}

/// Saves the colour gradient of the game's overlay and F10 menu panel
/// (`panel_theme` in the game's settings.ini, the same line the F10 menu
/// writes): the launcher's Settings dialog picks it at once, not only with
/// the next Save or Start.
pub fn save_panel_theme(root: &Path, theme: &str) -> Result<(), String> {
    if !THEMES.contains(&theme) {
        return Err(format!("not a panel theme: {theme}"));
    }
    let path = settings_path(root);
    let mut lines = ini::read_lines(&path);
    ini::set_settings(&mut lines, &[("panel_theme".to_owned(), theme.to_owned())])?;
    ini::write_lines(&path, &lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hw::Hardware;

    fn hw() -> Hardware {
        Hardware::from_parts(&[], 0, 0, |_| 0)
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }

    #[test]
    fn a_new_folder_is_a_first_run_with_series_x() {
        let dir = tempfile::tempdir().unwrap();
        let s = snapshot(dir.path(), hw());
        assert!(s.first_run);
        assert_eq!(s.console, "x");
        assert!(!s.game_dir_ok);
        assert!(s.options.is_empty() && s.settings.is_empty() && s.bindings.is_empty());
    }

    #[test]
    fn save_writes_the_four_files_and_the_next_start_reads_them() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("options.ini"), "; mine\r\nframe_rate = 30\r\ndarner_mouse = on\r\nwave_lanes = 64\r\n").unwrap();
        let r = save(
            root,
            &SavePayload {
                console: "s".into(),
                options: pairs(&[("wave_lanes", "default"), ("xess_fg", "2")]),
                settings: pairs(&[("resolution", "2560x1440"), ("frame_rate", "60"), ("darner_mouse", "on")]),
                bindings: pairs(&[("MoveUp", "W"), ("A", "Space, Enter")]),
            },
        )
        .unwrap();
        assert!(r.bad_key.is_none());
        let s = snapshot(root, hw());
        assert!(!s.first_run);
        assert_eq!(s.console, "s");
        // the options that the game's settings now hold are released
        assert_eq!(s.options["frame_rate"], "default");
        assert_eq!(s.options["darner_mouse"], "default");
        assert_eq!(s.options["antilag2"], "menu");
        assert_eq!(s.options["wave_lanes"], "default");
        assert_eq!(s.options["xess_fg"], "2");
        assert_eq!(fs::read_to_string(root.join("options.ini")).unwrap().lines().next().unwrap(), "; mine");
        assert_eq!(s.settings["resolution"], "2560x1440");
        assert_eq!(s.bindings["A"], "Space, Enter");
        let settings = fs::read_to_string(settings_path(root)).unwrap();
        assert!(settings.starts_with("[picture]"), "{settings}");
    }

    #[test]
    fn the_launcher_language_and_banner_round_trip_and_a_save_keeps_them() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        save_ui(root, "ru", "red").unwrap();
        let s = snapshot(root, hw());
        assert_eq!((s.lang.as_str(), s.banner.as_str()), ("ru", "red"));
        save(
            root,
            &SavePayload { console: "s".into(), options: vec![], settings: vec![], bindings: vec![] },
        )
        .unwrap();
        let s = snapshot(root, hw());
        assert_eq!((s.lang.as_str(), s.banner.as_str()), ("ru", "red"));
        assert_eq!(s.console, "s");
        assert_eq!(fs::read_to_string(root.join("launcher.ini")).unwrap().lines().nth(1), Some("lang = ru"));
        assert_eq!(fs::read_to_string(root.join("launcher.ini")).unwrap().lines().nth(2), Some("banner = red"));
    }

    #[test]
    fn a_language_or_banner_it_does_not_hold_falls_back() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("launcher.ini"), "x\r\nlang = de\r\nbanner = neon\r\n").unwrap();
        let s = snapshot(dir.path(), hw());
        assert_eq!((s.lang.as_str(), s.banner.as_str()), ("en", "random"));
        assert!(save_ui(dir.path(), "fr", "neon").is_err());
        assert_eq!(fs::read_to_string(dir.path().join("launcher.ini")).unwrap().lines().nth(2), Some("banner = neon"));
    }

    /// A `theme` line of an earlier build (the panels' colour it had) is not a
    /// `banner` value: it is passed over, and the banner keeps its default.
    #[test]
    fn an_old_theme_line_is_not_read_as_a_banner() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("launcher.ini"), "x\r\nlang = ru\r\ntheme = midnight\r\n").unwrap();
        let s = snapshot(dir.path(), hw());
        assert_eq!((s.lang.as_str(), s.banner.as_str()), ("ru", "random"));
    }

    #[test]
    fn the_overlay_panel_theme_is_saved_into_the_games_settings() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        save_panel_theme(root, "glacier").unwrap();
        assert_eq!(snapshot(root, hw()).settings["panel_theme"], "glacier");
        // the file the game's F10 menu reads and writes itself
        let text = fs::read_to_string(settings_path(root)).unwrap();
        assert_eq!(text, "[picture]\r\npanel_theme = glacier\r\n");
        save_panel_theme(root, "midnight").unwrap();
        assert_eq!(snapshot(root, hw()).settings["panel_theme"], "midnight");
        // a theme that is not one changes nothing
        assert!(save_panel_theme(root, "neon").is_err());
        assert_eq!(snapshot(root, hw()).settings["panel_theme"], "midnight");
    }

    #[test]
    fn nothing_typed_and_no_bindings_file_makes_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let p = SavePayload { console: "x".into(), options: vec![], settings: vec![], bindings: pairs(&[("MoveUp", "  ")]) };
        save(dir.path(), &p).unwrap();
        assert!(!dir.path().join("bindings.ini").exists());
    }

    #[test]
    fn a_wrong_key_is_reported_and_the_rest_is_saved() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("bindings.ini"), "A = Space\r\n").unwrap();
        let p = SavePayload {
            console: "x".into(),
            options: pairs(&[("gpu_debug", "off")]),
            settings: vec![],
            bindings: pairs(&[("A", "Q"), ("B", "Banana")]),
        };
        let r = save(dir.path(), &p).unwrap();
        assert_eq!(r.bad_key.unwrap().button, "B");
        assert_eq!(fs::read_to_string(dir.path().join("bindings.ini")).unwrap(), "A = Space\r\n");
        assert_eq!(snapshot(dir.path(), hw()).options["gpu_debug"], "off");
    }

    #[test]
    fn a_console_that_is_not_one_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let p = SavePayload { console: "z".into(), options: vec![], settings: vec![], bindings: vec![] };
        assert!(save(dir.path(), &p).is_err());
        assert!(!dir.path().join("launcher.ini").exists());
    }

    #[test]
    fn the_game_folder_must_hold_the_game() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("pkg");
        let game = dir.path().join("game");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&game).unwrap();
        assert!(set_game_dir(&root, game.to_str().unwrap()).is_err());
        assert!(!game_dir(&root).1);
        fs::write(game.join(GAME_EXE), "").unwrap();
        let quoted = format!("\"{}\"", game.display());
        let saved = set_game_dir(&root, &quoted).unwrap();
        let (dir_now, ok) = game_dir(&root);
        assert!(ok);
        assert_eq!(dir_now, saved);
        assert!(!saved.starts_with(r"\\?\"));
    }

    #[test]
    fn the_game_is_found_from_a_file_a_parent_or_a_subfolder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("pkg");
        let game = dir.path().join("Games").join("GTA6");
        let deep = game.join("Binaries").join("x64");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&deep).unwrap();
        fs::write(game.join(GAME_EXE), "").unwrap();
        let want = fs::canonicalize(&game).unwrap();
        let same = |s: String| fs::canonicalize(s).unwrap() == want;
        // the .exe itself
        assert!(same(set_game_dir(&root, game.join(GAME_EXE).to_str().unwrap()).unwrap()));
        // a folder above: Games
        assert!(same(set_game_dir(&root, dir.path().join("Games").to_str().unwrap()).unwrap()));
        // a folder below: Binaries\x64
        assert!(same(set_game_dir(&root, deep.to_str().unwrap()).unwrap()));
        // another file, a missing folder, an empty one
        fs::write(game.join("other.exe"), "").unwrap();
        assert!(set_game_dir(&root, game.join("other.exe").to_str().unwrap()).is_err());
        assert!(set_game_dir(&root, dir.path().join("nope").to_str().unwrap()).is_err());
        assert!(set_game_dir(&root, root.to_str().unwrap()).is_err());
    }

    #[test]
    fn plain_paths_lose_the_verbatim_prefix() {
        assert_eq!(plain_path(Path::new(r"\\?\C:\Games\GTA6")), r"C:\Games\GTA6");
        assert_eq!(plain_path(Path::new(r"\\?\UNC\nas\games\GTA6")), r"\\nas\games\GTA6");
        assert_eq!(plain_path(Path::new(r"D:\x")), r"D:\x");
    }

    #[test]
    fn the_package_folder_is_found() {
        assert_eq!(find_root(None, Path::new("/pkg/bin")), PathBuf::from("/pkg"));
        assert_eq!(find_root(None, Path::new("/pkg/Bin")), PathBuf::from("/pkg"));
        assert_eq!(find_root(None, Path::new("/pkg")), PathBuf::from("/pkg"));
        assert_eq!(find_root(Some("/x".into()), Path::new("/pkg/bin")), PathBuf::from("/x"));
    }

    #[test]
    fn a_program_run_from_inside_the_repository_takes_its_package_outside_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("larp-amd");
        let exe_dir = root.join("target").join("release");
        let safe = dir.path().join("package");
        fs::create_dir_all(&exe_dir).unwrap();
        fs::write(root.join(ROOT_MARKER), "").unwrap();
        fs::write(exe_dir.join("game-dir.txt"), r"D:\Games\TheGame").unwrap();
        // without --root and with one: the package never stays inside the repository
        assert_eq!(find_root_with(Some(&safe), None, &exe_dir), safe);
        assert_eq!(find_root_with(Some(&safe), Some(root.clone()), &exe_dir), safe);
        // the game the user picked once is remembered: not a first run again
        assert_eq!(fs::read_to_string(safe.join("game-dir.txt")).unwrap(), r"D:\Games\TheGame");
        // a file the moved package made its own is never run over
        fs::write(safe.join("game-dir.txt"), r"D:\Games\Another").unwrap();
        find_root_with(Some(&safe), None, &exe_dir);
        assert_eq!(fs::read_to_string(safe.join("game-dir.txt")).unwrap(), r"D:\Games\Another");
        // and the cache and data it starts are outside the tree the engine refuses
        let cache = find_root_with(Some(&safe), None, &exe_dir).join("cache");
        assert!(fs::canonicalize(&root).unwrap().join("cache") != fs::canonicalize(&cache).unwrap_or(cache.clone()));
    }

    #[test]
    fn without_a_folder_named_the_package_lands_beside_the_tree() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("larp-amd");
        let exe_dir = root.join("target").join("release");
        fs::create_dir_all(&exe_dir).unwrap();
        fs::write(root.join(ROOT_MARKER), "").unwrap();
        fs::write(exe_dir.join("game-dir.txt"), r"D:\Games\TheGame").unwrap();
        // the package is made beside the tree, on the drive the tree itself is on
        let beside = dir.path().join("larp-amd-package");
        assert_eq!(find_root_with(None, None, &exe_dir), beside);
        assert_eq!(fs::read_to_string(beside.join("game-dir.txt")).unwrap(), r"D:\Games\TheGame");
        assert_eq!(find_root_with(None, Some(root.clone()), &exe_dir), beside);
    }
}

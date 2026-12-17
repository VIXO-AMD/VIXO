//! The launcher's window: `larp` without a command. The logic is in `launcher-core`, the page in `ui/`.

use launcher_core::{
    app::{self, SavePayload, SaveResult, Snapshot},
    hw::{Gpu, Hardware},
    ini, pack, play,
};
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command, sync::Mutex};
use serde::Deserialize;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

struct Root(PathBuf);

fn hidden(cmd: &mut Command) -> &mut Command {
    cmd.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
}

/// Cards, memory and the card's video memory, asked of Windows in one go. Win32_VideoController stops at
/// 4 GB, so the display driver's own registry entry gives the size.
const PROBE: &str = r#"
$ErrorActionPreference='SilentlyContinue'
$g=@(Get-CimInstance Win32_VideoController|ForEach-Object{[pscustomobject]@{name=$_.Name;driver=$_.DriverVersion}})
$os=Get-CimInstance Win32_OperatingSystem
$class='HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'
$v=@(Get-ChildItem $class|Where-Object{$_.PSChildName -match '^\d{4}$'}|ForEach-Object{
  $p=Get-ItemProperty $_.PSPath; $m=$p.'HardwareInformation.qwMemorySize'
  if($m -is [byte[]] -and $m.Length -ge 8){$m=[BitConverter]::ToUInt64($m,0)}
  if($p.DriverDesc -and $m){[pscustomobject]@{name=[string]$p.DriverDesc;bytes=[double]$m}}})
[pscustomobject]@{gpus=$g;ram=[uint64]$os.TotalVisibleMemorySize;commit=[uint64]$os.TotalVirtualMemorySize;vram=$v}|ConvertTo-Json -Depth 4 -Compress
"#;

#[derive(serde::Deserialize, Default)]
struct Probe {
    #[serde(default, deserialize_with = "list")]
    gpus: Vec<ProbeGpu>,
    #[serde(default)]
    ram: u64,
    #[serde(default)]
    commit: u64,
    #[serde(default, deserialize_with = "list")]
    vram: Vec<ProbeVram>,
}
#[derive(serde::Deserialize)]
struct ProbeGpu {
    name: Option<String>,
    driver: Option<String>,
}
#[derive(serde::Deserialize)]
struct ProbeVram {
    name: String,
    bytes: f64,
}
/// PowerShell writes one item as an object, not a list of one.
fn list<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(d: D) -> Result<Vec<T>, D::Error> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum One<T> {
        Many(Vec<T>),
        One(T),
        Nothing(()),
    }
    Ok(match One::deserialize(d)? {
        One::Many(v) => v,
        One::One(x) => vec![x],
        One::Nothing(()) => vec![],
    })
}

fn hardware() -> Hardware {
    let out = hidden(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", PROBE])).output();
    let probe: Probe = out
        .ok()
        .and_then(|o| serde_json::from_slice(&o.stdout).ok())
        .unwrap_or_default();
    let gpus: Vec<Gpu> = probe
        .gpus
        .into_iter()
        .map(|g| Gpu { name: g.name.unwrap_or_default(), driver: g.driver.unwrap_or_default() })
        .collect();
    Hardware::from_parts(&gpus, probe.ram, probe.commit, |name| {
        probe.vram.iter().find(|v| v.name == name).map_or(0, |v| (v.bytes / 1_073_741_824.0).round() as u32)
    })
}

#[tauri::command]
async fn snapshot(root: State<'_, Root>) -> Result<Snapshot, String> {
    let root = root.0.clone();
    tauri::async_runtime::spawn_blocking(move || app::snapshot(&root, hardware())).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn save(root: State<'_, Root>, payload: SavePayload) -> Result<SaveResult, String> {
    app::save(&root.0, &payload)
}

/// The launcher's own two settings: the language of its window and the
/// colour of its banner, into launcher.ini.
#[tauri::command]
fn save_ui(root: State<'_, Root>, lang: String, banner: String) -> Result<(), String> {
    app::save_ui(&root.0, &lang, &banner)
}

/// The colour gradient of the game's overlay and F10 menu panel, into the
/// game's settings.ini at once (the launcher's Settings dialog picks it).
#[tauri::command]
fn save_panel_theme(root: State<'_, Root>, theme: String) -> Result<(), String> {
    app::save_panel_theme(&root.0, &theme)
}

/// Where a dialog starts: the game's folder as it is now, if there is one.
fn start_dir(root: &std::path::Path) -> Option<PathBuf> {
    let (dir, _) = app::game_dir(root);
    let p = PathBuf::from(dir);
    if p.is_dir() { Some(p) } else { None }
}

/// The game's folder: asks with the system dialog (a folder, or with `exe` the game's .exe itself).
/// `None` when closed without a pick.
#[tauri::command]
async fn pick_game_dir(app: tauri::AppHandle, root: State<'_, Root>, exe: bool) -> Result<Option<String>, String> {
    let mut dialog = app.dialog().file();
    if let Some(dir) = start_dir(&root.0) {
        dialog = dialog.set_directory(dir);
    }
    let pick = if exe {
        dialog.set_title("The game: game_scarlett_master.exe").add_filter("The game (game_scarlett_master.exe)", &["exe"]).blocking_pick_file()
    } else {
        dialog.set_title("The game's folder: the one with game_scarlett_master.exe").blocking_pick_folder()
    };
    let Some(pick) = pick else { return Ok(None) };
    let path = pick.into_path().map_err(|e| e.to_string())?;
    app::set_game_dir(&root.0, &path.display().to_string()).map(Some)
}

#[tauri::command]
fn start_game(root: State<'_, Root>, console: String) -> Result<(), String> {
    let (_, ok) = app::game_dir(&root.0);
    if !ok {
        return Err("Pick the game's folder first.".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(&exe);
    cmd.arg("play").arg("--root").arg(&root.0);
    if console == "s" {
        cmd.arg("--series-s");
    }
    // The engine brings this window back when the game's window is closed
    // (crates/larp-hle/src/modules/lifecycle.rs reads LARP_LAUNCHER).
    // Quoted: the path can hold spaces.
    cmd.env("LARP_LAUNCHER", format!("\"{}\"", exe.display()));
    cmd.current_dir(&root.0);
    cmd.creation_flags(0x0000_0010); // CREATE_NEW_CONSOLE: the run's own window
    cmd.spawn().map(|_| ()).map_err(|e| format!("the game did not start: {e}"))
}

/// The building of every shader ahead (`prepare-shaders`), as `start_game`
/// started `play`: its child, that `prepare_progress` asks after and ends.
static PREPARE: Mutex<Option<std::process::Child>> = Mutex::new(None);

/// Builds every shader of the game's files into the disk cache in one go,
/// without starting the game: `larp prepare-shaders <game's folder>
/// --pipelines` with the switches of options.ini (the cache folder and the
/// translation settings among them), its output in
/// `logs\prepare-shaders.log`, whose `READING`/`PROGRESS` lines the Start
/// page shows.
#[tauri::command]
fn prepare_shaders(root: State<'_, Root>) -> Result<(), String> {
    let (dir, ok) = app::game_dir(&root.0);
    if !ok || dir.is_empty() {
        return Err("Pick the game's folder first.".into());
    }
    {
        let mut prepare = PREPARE.lock().map_err(|e| e.to_string())?;
        if prepare
            .as_mut()
            .is_some_and(|child| child.try_wait().map(|w| w.is_none()).unwrap_or(false))
        {
            return Err("The shaders are being built already.".into());
        }
        *prepare = None;
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let bin = exe.parent().map(PathBuf::from).ok_or("larp.exe has no folder")?;
    let options_file = root.0.join("options.ini");
    let opt =
        play::Options::parse(&ini::read_lines(&options_file), &options_file).map_err(|e| e.to_string())?;
    if opt.get("shader_replace") == "off" {
        let _ = std::fs::create_dir_all(play::no_replacements(&bin));
    }
    let logs = root.0.join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
    let log = logs.join("prepare-shaders.log");
    let errors = logs.join("prepare-shaders.log.err");
    let mut cmd = Command::new(&exe);
    cmd.arg("prepare-shaders").arg(&dir).arg("--pipelines");
    cmd.current_dir(&root.0);
    // Only these switches: none taken over from the shell this is started in.
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().to_ascii_uppercase().starts_with("LARP_") {
            cmd.env_remove(name);
        }
    }
    cmd.envs(opt.switches(&root.0, &bin, false));
    hidden(&mut cmd).stdout(
        std::fs::File::create(&log).map_err(|e| format!("creating {}: {e}", log.display()))?,
    );
    cmd.stderr(
        std::fs::File::create(&errors).map_err(|e| format!("creating {}: {e}", errors.display()))?,
    );
    let child = cmd.spawn().map_err(|e| format!("the shaders were not built: {e}"))?;
    *PREPARE.lock().map_err(|e| e.to_string())? = Some(child);
    Ok(())
}

/// How the building of every shader ahead stands: whether it still runs,
/// and its last `READING`/`PROGRESS`/`prepared` line (the log's last one of
/// those). `None` with no line yet.
#[derive(serde::Serialize)]
struct PrepareProgress {
    running: bool,
    line: Option<String>,
}

#[tauri::command]
fn prepare_progress(root: State<'_, Root>) -> Result<PrepareProgress, String> {
    // Ended: its error lines go after the rest of the log, as `play` does.
    let running = {
        let mut prepare = PREPARE.lock().map_err(|e| e.to_string())?;
        match prepare.as_mut().map(|child| child.try_wait()) {
            Some(Ok(Some(_))) => {
                drop(prepare);
                if let Ok(bytes) = std::fs::read(root.0.join("logs").join("prepare-shaders.log.err")) {
                    if let Ok(mut file) = std::fs::OpenOptions::new()
                        .append(true)
                        .open(root.0.join("logs").join("prepare-shaders.log"))
                    {
                        use std::io::Write as _;
                        let _ = file.write_all(&bytes);
                    }
                }
                let _ = std::fs::remove_file(root.0.join("logs").join("prepare-shaders.log.err"));
                *PREPARE.lock().map_err(|e| e.to_string())? = None;
                false
            }
            Some(Ok(None)) => true,
            Some(Err(_)) | None => false,
        }
    };
    let line = std::fs::read_to_string(root.0.join("logs").join("prepare-shaders.log"))
        .ok()
        .and_then(|text| {
            text.lines()
                .rev()
                .find(|l| {
                    l.starts_with("READING") || l.starts_with("PROGRESS") || l.starts_with("prepared")
                })
                .map(str::to_owned)
        });
    Ok(PrepareProgress { running, line })
}

fn show_in_explorer(path: &std::path::Path, select: bool) {
    let mut cmd = Command::new("explorer.exe");
    if select {
        cmd.arg(format!("/select,{}", path.display()));
    } else {
        cmd.arg(path);
    }
    let _ = cmd.spawn();
}

#[tauri::command]
fn open_logs(root: State<'_, Root>) -> Result<(), String> {
    let dir = root.0.join("logs");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    show_in_explorer(&dir, false);
    Ok(())
}

/// Returns the zip's path, or `None` when there are no logs yet.
#[tauri::command]
fn zip_logs(root: State<'_, Root>) -> Result<Option<String>, String> {
    let user = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    let made = pack::zip_logs(&root.0, &user)?;
    if let Some(path) = &made {
        show_in_explorer(path, true);
    }
    Ok(made.map(|p| p.display().to_string()))
}

#[tauri::command]
async fn export_settings(app: tauri::AppHandle, root: State<'_, Root>) -> Result<Option<String>, String> {
    let Some(to) = app
        .dialog()
        .file()
        .add_filter("Americas settings (*.zip)", &["zip"])
        .set_file_name(pack::default_export_name())
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let to = to.into_path().map_err(|e| e.to_string())?;
    pack::export_settings(&root.0, &to)?;
    Ok(Some(to.display().to_string()))
}

#[derive(serde::Serialize)]
struct Picked {
    path: String,
    count: usize,
}

#[tauri::command]
async fn pick_settings_zip(app: tauri::AppHandle) -> Result<Option<Picked>, String> {
    let Some(from) = app.dialog().file().add_filter("Americas settings (*.zip)", &["zip"]).blocking_pick_file() else {
        return Ok(None);
    };
    let path = from.into_path().map_err(|e| e.to_string())?;
    let count = pack::inspect_settings_zip(&path)?;
    if count == 0 {
        return Err("there are no Americas settings in this zip".into());
    }
    Ok(Some(Picked { path: path.display().to_string(), count }))
}

#[tauri::command]
fn import_settings(root: State<'_, Root>, path: String) -> Result<pack::Imported, String> {
    pack::import_settings(&root.0, std::path::Path::new(&path))
}

/// A picture of the user's own for the Start page: launcher-hero.jpg or .png next to the launcher, as a data URL.
#[tauri::command]
fn hero(root: State<'_, Root>) -> Option<String> {
    for (name, mime) in [("launcher-hero.jpg", "jpeg"), ("launcher-hero.png", "png")] {
        if let Ok(bytes) = std::fs::read(root.0.join(name)) {
            if bytes.len() < 12_000_000 {
                return Some(format!("data:image/{mime};base64,{}", base64(&bytes)));
            }
        }
    }
    None
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() / 3 * 4 + 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// `root`: what `--root` names; else the package's folder is found from the program's own.
pub fn run(root: Option<PathBuf>) -> anyhow::Result<()> {
    crate::console::detach();
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default();
    let root = app::find_root(root, &exe_dir);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Root(root))
        .invoke_handler(tauri::generate_handler![
            snapshot, save, save_ui, save_panel_theme, pick_game_dir, start_game, open_logs, zip_logs, export_settings, pick_settings_zip,
            import_settings, hero, prepare_shaders, prepare_progress
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}

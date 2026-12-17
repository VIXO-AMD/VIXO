//! `larp play`: the start of the game that `bin\launch.ps1` made. Reads game-dir.txt and
//! options.ini, sets the `LARP_*` switches, and runs `larp run` with its output in logs\play.log.

use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, bail};
use launcher_core::{app, ini, play};

use crate::console;

/// logs\system.log: the hardware and Windows of this PC, for bug reports (no user or machine names).
const SYSTEM_LOG: &str = r#"
$gpu = Get-CimInstance Win32_VideoController | Where-Object { $_.Name -notmatch 'Basic|Virtual|Remote' }
$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
$os = Get-CimInstance Win32_OperatingSystem
$sys = @(
    ('graphics: ' + (($gpu | ForEach-Object { '{0} (driver {1})' -f $_.Name, $_.DriverVersion }) -join '; '))
    ('cpu:      ' + $cpu)
    ('ram:      {0:N1} GB, commit limit (RAM + page file) {1:N1} GB' -f ($os.TotalVisibleMemorySize / 1MB), ($os.TotalVirtualMemorySize / 1MB))
    ('windows:  {0} {1} (build {2})' -f $os.Caption, $os.Version, $os.BuildNumber)
    ('console:  ' + $env:PLAY_CONSOLE)
    ('options:  ' + $env:PLAY_OPTIONS)
)
Set-Content -LiteralPath $env:PLAY_SYSLOG -Value $sys -Encoding utf8
"#;

/// Intel XeSS frame generation: Intel's own SDK release, fetched once into bin\xess (pinned and
/// checked against its SHA-256; not shipped: Intel's licence, and 77 MB).
const GET_XESS: &str = r#"
$ErrorActionPreference = 'Stop'
$url = 'https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip'
$sha = '88B8A373F30E33F3558A77A93E634F11B8132FC3047EA1A8EDEEAD32B8471990'
$dir = Join-Path $env:PLAY_BIN 'xess'
$tmp = Join-Path $env:TEMP ('larp-xess-' + (Get-Random))
$code = 0
try {
    New-Item -ItemType Directory -Force $tmp, $dir | Out-Null
    $zip = Join-Path $tmp 'xess.zip'
    Write-Host 'Intel XeSS: downloading Intel''s SDK once (77 MB) from github.com/intel/xess ...'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $ProgressPreference = 'SilentlyContinue'
    Invoke-WebRequest $url -OutFile $zip -UseBasicParsing -TimeoutSec 900
    if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $sha) { throw 'the download is not Intel''s file (hash mismatch)' }
    Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $tmp 'x')
    foreach ($f in 'libxess_fg.dll', 'libxell.dll') { Copy-Item -LiteralPath (Join-Path $tmp ('x\bin\' + $f)) $dir -Force }
    Copy-Item -LiteralPath (Join-Path $tmp 'x\LICENSE.txt') (Join-Path $dir 'LICENSE-XeSS.txt') -Force
} catch {
    Write-Host ('Intel XeSS: not downloaded (' + $_.Exception.Message + '); this run uses the frame generation of F10.')
    $code = 1
} finally { if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue } }
exit $code
"#;

fn powershell(script: &str) -> Command {
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    command
}

fn xess_there(bin: &Path) -> bool {
    let dir = bin.join("xess");
    dir.join("libxess_fg.dll").is_file() && dir.join("libxell.dll").is_file()
}

/// Never returns: ends with the game's exit code, as the script did.
pub fn main(root: Option<PathBuf>, series_s: bool, intro: bool) -> ! {
    console::ensure();
    let code = start(root, series_s, intro).unwrap_or_else(|e| {
        eprintln!("{e:#}");
        1
    });
    console::pause_if_own();
    std::process::exit(code);
}

fn start(root: Option<PathBuf>, series_s: bool, intro: bool) -> Result<i32> {
    let exe = std::env::current_exe().context("locating larp.exe")?;
    let bin = exe.parent().context("larp.exe has no folder")?;
    let root = std::path::absolute(app::find_root(root, bin))?;

    let (game_dir, _) = app::game_dir(&root);
    if game_dir.is_empty() {
        bail!("no game-dir.txt: open the launcher (larp.exe) and pick the game's folder");
    }
    let title = Path::new(&game_dir).join(app::GAME_EXE);
    if !title.is_file() {
        bail!("no game at {}: pick the game's folder again in the launcher", title.display());
    }

    let options_file = root.join("options.ini");
    let opt = play::Options::parse(&ini::read_lines(&options_file), &options_file).map_err(anyhow::Error::msg)?;

    let xess = opt.get("xess_fg") != "off"
        && (xess_there(bin)
            || powershell(GET_XESS).env("PLAY_BIN", bin).status().is_ok_and(|s| s.success()));

    if opt.get("shader_replace") == "off" {
        fs::create_dir_all(play::no_replacements(bin))?;
    }
    let logs = root.join("logs");
    for dir in [root.join("cache"), root.join("data"), logs.clone()] {
        fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    }

    let console_name = if series_s { "Xbox Series S" } else { "Xbox Series X" };
    // Best effort, as before: a PC that cannot answer still starts the game.
    let _ = powershell(SYSTEM_LOG)
        .env("PLAY_SYSLOG", logs.join("system.log"))
        .env("PLAY_CONSOLE", console_name)
        .env("PLAY_OPTIONS", opt.line())
        .output();

    if series_s {
        let settings = app::settings_path(&root);
        let now = fs::read(&settings).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
        if let (Some(text), Some(dir)) = (play::series_s_lighting(now.as_deref()), settings.parent()) {
            // Best effort too.
            let _ = fs::create_dir_all(dir).and_then(|()| fs::write(&settings, text));
        }
    }

    let log = logs.join("play.log");
    let errors = logs.join("play.log.err");
    println!("game: {}, as an {console_name}", title.display());
    println!(
        "options.ini: frame rate {} (default: the game's settings, F10 or the launcher), stream budget {}",
        opt.get("frame_rate"),
        opt.get("stream_budget")
    );
    println!("log:  {}", log.display());

    let status = {
        let mut engine = Command::new(&exe);
        engine.args(opt.engine_args(&title, series_s, intro)).current_dir(&root);
        // Only these switches: none taken over from the shell this is started in.
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().to_ascii_uppercase().starts_with("LARP_") {
                engine.env_remove(name);
            }
        }
        engine.envs(opt.switches(&root, bin, xess));
        // The launcher window back after the game's window is closed: the
        // GUI names this program in LARP_LAUNCHER when it starts the game;
        // the engine (modules/lifecycle.rs) starts it again from there.
        if let Some(line) = std::env::var_os("LARP_LAUNCHER").filter(|v| !v.is_empty()) {
            engine.env("LARP_LAUNCHER", line);
        }
        engine
            .stdout(File::create(&log).with_context(|| format!("creating {}", log.display()))?)
            .stderr(File::create(&errors).with_context(|| format!("creating {}", errors.display()))?)
            .status()
            .context("starting the game")?
    };

    if let Ok(bytes) = fs::read(&errors) {
        if let Ok(mut file) = fs::OpenOptions::new().append(true).open(&log) {
            let _ = file.write_all(&bytes);
        }
        // Held open by a game that started itself again: then it stays.
        let _ = fs::remove_file(&errors);
    }
    let code = status.code().unwrap_or(1);
    println!("exit {code}");
    Ok(code)
}

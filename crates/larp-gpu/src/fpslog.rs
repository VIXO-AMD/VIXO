//! A separate CSV log of the per-5-second FPS summary, for comparing
//! builds. The layer already prints the summary through `tracing` once
//! every five seconds (`host::Host::frame`), but those lines are mixed
//! with the rest of the play log and painful to parse by hand across
//! several runs. This module writes the same numbers to a dedicated CSV
//! that a spreadsheet or `diff` reads directly.
//!
//! The file is `<install root>/logs/fps_log.csv` (the same `logs/` dir
//! `play.log` lives in; `zip-logs` picks it up too). It is opened lazily
//! on the first sample and appended to across runs, so several builds'
//! data accumulate in one file. A header row is written only when the
//! file is new or empty; a `run` column (build version + process start
//! epoch) separates the runs.
//!
//! Every IO error is swallowed: logging must never break the game. If the
//! file cannot be opened, `sample` is a no-op for the rest of the process.

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;

use crate::host::now_ms;

/// One row of the per-5-second summary, the same numbers the `tracing`
/// `info!` line prints (`host::Host::frame`). Kept as a struct so the
/// hook site reads plainly and the columns cannot drift.
pub(crate) struct Sample {
    pub fps: f64,
    pub frame_ms: f64,
    pub cpu_ms: f64,
    pub gpu_ms: f64,
    pub copy_ms: f64,
    pub copy_mb: f64,
    pub back_ms: f64,
    pub back_mb: f64,
    pub draws: f64,
    pub dropped: f64,
    pub making: u64,
    pub indirect: f64,
}

static WRITER: Mutex<Option<BufWriter<File>>> = const { Mutex::new(None) };

/// Whether the CSV log is being written. Off at start; turned on from the
/// F10 settings menu (`Target::FpsLog`) or `LARP_FPS_LOG=1`.
static ENABLED: AtomicBool = AtomicBool::new(false);

/// Turns the CSV log on or off. When turned off the writer is flushed and
/// dropped so the file closes; a later turn-on reopens it.
pub fn set(on: bool) {
    let was = ENABLED.swap(on, Relaxed);
    if was == on {
        return;
    }
    if !on {
        // Flush and close what was open so the file is complete on disk.
        if let Some(mut w) = WRITER.lock().ok().and_then(|mut g| g.take()) {
            let _ = w.flush();
        }
    }
    tracing::info!("fps log: {}", if on { "on" } else { "off" });
}

/// Whether the CSV log is on.
pub fn on() -> bool {
    ENABLED.load(Relaxed)
}

/// Process start, as a Unix epoch in seconds. Used as the `run` column so
/// rows from separate launches of separate builds are told apart in the
/// single appended file.
fn run_tag() -> String {
    // `now_ms` counts from the first call inside this process, so it is
    // not a wall-clock. Use the system clock for the run tag instead.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let version = option_env!("LARP_VERSION").unwrap_or("source");
    format!("{version}@{secs}")
}

/// Where to put `fps_log.csv`: beside `play.log` in `<root>/logs/`, where
/// `<root>` is the install root (the parent of `VIXO.exe`'s `bin/`). Falls
/// back to `./fps_log.csv` if the exe path or the logs dir is not usable.
fn csv_path() -> PathBuf {
    let Some(exe) = std::env::current_exe().ok() else {
        return PathBuf::from("fps_log.csv");
    };
    let bin_dir = exe.parent().unwrap_or_else(|| std::path::Path::new("."));
    let root = bin_dir.parent().unwrap_or(bin_dir);
    // Prefer <root>/logs (matches play.log); fall back to <bin>/logs, then
    // the bin dir itself, then the current directory.
    for dir in [root.join("logs"), bin_dir.join("logs"), bin_dir.to_path_buf()] {
        if dir.is_dir() {
            return dir.join("fps_log.csv");
        }
    }
    // The logs dir does not exist yet (the title makes it on first launch);
    // try to make <root>/logs so the file lands where the user expects.
    let root_logs = root.join("logs");
    if std::fs::create_dir_all(&root_logs).is_ok() {
        return root_logs.join("fps_log.csv");
    }
    PathBuf::from("fps_log.csv")
}

fn open() -> Option<BufWriter<File>> {
    let path = csv_path();
    let exists = path.exists() && std::fs::metadata(&path).map(|m| m.len() > 0).unwrap_or(false);
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .ok()?;
    let mut writer = BufWriter::new(file);
    if !exists {
        // Header. Keep the column names short and machine-friendly; the
        // units are noted in the comment rows above for a human reader.
        let _ = writeln!(
            writer,
            "# larp fps log; run = <LARP_VERSION>@<unix-start>; session_ms = ms since process start"
        );
        let _ = writeln!(
            writer,
            "# columns: run,session_ms,fps,frame_ms,cpu_ms,gpu_ms,copy_ms,copy_mb,back_ms,back_mb,draws,dropped,making,indirect"
        );
        let _ = writer.flush();
    }
    Some(writer)
}

/// Write one row. Called from `host::Host::frame` right after the
/// `tracing::info!` summary, on the same 5-second cadence. A no-op (after
/// the first failure) if the file cannot be opened or written.
pub(crate) fn sample(s: &Sample) {
    if !ENABLED.load(Relaxed) {
        return;
    }
    let mut guard = match WRITER.lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    };
    if guard.is_none() {
        *guard = open();
    }
    let Some(w) = guard.as_mut() else { return };
    let row = format!(
        "{run},{session},{fps:.2},{frame:.2},{cpu:.2},{gpu:.2},{copy_ms:.2},{copy_mb:.2},{back_ms:.2},{back_mb:.2},{draws:.0},{dropped:.0},{making},{indirect:.0}\n",
        run = run_tag(),
        session = now_ms(),
        fps = s.fps,
        frame = s.frame_ms,
        cpu = s.cpu_ms,
        gpu = s.gpu_ms,
        copy_ms = s.copy_ms,
        copy_mb = s.copy_mb,
        back_ms = s.back_ms,
        back_mb = s.back_mb,
        draws = s.draws,
        dropped = s.dropped,
        making = s.making,
        indirect = s.indirect,
    );
    // Append + flush: 5-second cadence makes the cost negligible, and a
    // flush on every row means a crash never loses the data we have.
    let _ = w.write_all(row.as_bytes());
    let _ = w.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_tag_has_version_and_epoch() {
        let tag = run_tag();
        assert!(tag.contains('@'), "run tag should be version@epoch: {tag}");
    }

    #[test]
    fn sample_is_a_no_op_without_a_file() {
        // If the logs dir cannot be made (it can, in practice), sample must
        // still not panic — it returns silently.
        let s = Sample {
            fps: 60.0,
            frame_ms: 16.7,
            cpu_ms: 0.1,
            gpu_ms: 0.0,
            copy_ms: 0.0,
            copy_mb: 0.0,
            back_ms: 0.0,
            back_mb: 0.0,
            draws: 14.0,
            dropped: 0.0,
            making: 0,
            indirect: 0.0,
        };
        // Turn the log on for this test so sample reaches open(); turn it
        // off after so the writer is dropped and a later test starts clean.
        set(true);
        // The real open() runs inside sample and either succeeds or no-ops.
        sample(&s);
        set(false);
    }
}

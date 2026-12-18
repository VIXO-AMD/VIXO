//! Starting the game: what `bin\launch.ps1` and `series-x.cmd` / `series-s.cmd` did, without the
//! process, console and download parts (those are in the program). Plain data in, plain data out.

use regex::Regex;
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

/// The keys of options.ini that change how the game starts, with the value of a key left out.
const DEFAULTS: [(&str, &str); 28] = [
    ("frame_rate", "default"), ("stream_budget", "default"), ("wave_lanes", "default"), ("darner_mouse", "default"),
    ("fsr_fg_version", "default"), ("gpu_debug", "on"), ("mesh_counts", "default"), ("heap_first_lane", "default"),
    ("audio_gain", "default"), ("audio_reverb", "on"), ("byte_views", "default"), ("shader_replace", "on"),
    ("pipeline_wait", "full"), ("cpu_cores", "fast"), ("compile_threads", "max"), ("leave_out", "none"),
    ("fg_hudless", "on"), ("heap_nonuniform", "default"), ("no_live_quads", "default"), ("amd_leave_out", "default"),
    ("defer_discards", "off"), ("pipeline_hold", "all"), ("fg_proxy", "off"), ("antilag2", "menu"), ("xess_fg", "off"),
    ("game_taa", "auto"), ("prompts", "auto"), ("bindings_only", "off"),
];

/// What each key may hold, as a pattern and in words. In the order the values are checked.
const RULES: [(&str, &str, &str); 28] = [
    ("frame_rate", "default|30|40|60", "default, 30, 40 or 60"),
    ("stream_budget", "default|[1-9][0-9]{0,6}", "default or a number of MB (as 2000)"),
    ("wave_lanes", "default|32|64", "default, 32 or 64"),
    ("darner_mouse", "default|off|on", "default, off or on"),
    ("fsr_fg_version", r"default|3\.1|4\.0", "default, 3.1 or 4.0"),
    ("gpu_debug", "off|on", "off or on"),
    ("pipeline_wait", "full|[1-9][0-9]?", "full or a number of milliseconds (as 8)"),
    ("cpu_cores", "fast|free|title", "fast, free or title"),
    ("compile_threads", "default|low|medium|high|max|[1-9]|[12][0-9]|3[0-2]", "default, max or a number from 1 to 32"),
    ("leave_out", "none|[0-9a-f]{16}(,[0-9a-f]{16})*", "none or shader hashes of 16 hex digits separated by commas"),
    ("fg_hudless", "off|on", "off or on"),
    ("heap_nonuniform", "default|off|on|(default,)?[0-9a-f]{16}(,[0-9a-f]{16})*", "default, on, off or shader hashes of 16 hex digits separated by commas"),
    ("no_live_quads", "default|off|all|[0-9a-f]{16}(,[0-9a-f]{16})*", "default, off, all or shader hashes of 16 hex digits separated by commas"),
    ("amd_leave_out", "default|off|on|((default|on),)?[0-9a-f]{16}(,[0-9a-f]{16})*", "default, off, on or shader hashes of 16 hex digits separated by commas"),
    ("pipeline_hold", "all|drawn", "all or drawn"),
    ("fg_proxy", "off|on", "off or on"),
    ("prompts", "auto|keys|playstation|xbox", "auto, keys, playstation or xbox"),
    ("bindings_only", "off|on", "off or on"),
    ("game_taa", "auto|keep", "auto or keep"),
    ("xess_fg", "off|2|3|4", "off, 2, 3 or 4"),
    ("antilag2", "menu|off|on", "menu, off or on"),
    ("defer_discards", "off|on", "off or on"),
    ("mesh_counts", "default|exact", "default or exact"),
    ("heap_first_lane", "default|on|off", "default, on or off"),
    ("audio_gain", r"default|[0-4](\.[0-9]+)?", "default or a number from 0 to 4 (as 0.5)"),
    ("audio_reverb", "on|off", "on or off"),
    ("byte_views", "default|off", "default or off"),
    ("shader_replace", "on|off", "on or off"),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Options(BTreeMap<&'static str, String>);

impl Options {
    pub fn get(&self, key: &str) -> &str {
        self.0.get(key).map_or("", String::as_str)
    }

    /// `key=value ...`, sorted by key: the line of system.log.
    pub fn line(&self) -> String {
        self.0.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ")
    }

    /// options.ini: `key = value` lines, `;` or `#` starts a comment. A key that does not exist
    /// or a value it cannot hold is an error, as before: a typo must not be passed over.
    pub fn parse(lines: &[String], ini: &Path) -> Result<Options, String> {
        let mut opt: BTreeMap<&'static str, String> =
            DEFAULTS.iter().map(|(k, v)| (*k, (*v).to_owned())).collect();
        for line in lines {
            let text = line.split([';', '#']).next().unwrap_or("").trim();
            if text.is_empty() {
                continue;
            }
            let found = text.split_once('=').and_then(|(k, v)| {
                let k = k.trim().to_lowercase();
                opt.keys().find(|known| **known == k).map(|known| (*known, v.trim().to_lowercase()))
            });
            let Some((key, value)) = found else { return Err(format!("{}: not an option: {line}", ini.display())) };
            opt.insert(key, value);
        }
        for (key, pattern, words) in RULES {
            let value = &opt[key];
            if !Regex::new(&format!("^(?:{pattern})$")).expect("a fixed pattern").is_match(value) {
                return Err(format!("{}: {key} is {words}, not {value}", ini.display()));
            }
        }
        Ok(Options(opt))
    }

    /// The `LARP_*` switches of a run: these and no others. `bin` is the program's folder, `root`
    /// the package's; `xess` says that Intel's two DLLs are there.
    pub fn switches(&self, root: &Path, bin: &Path, xess: bool) -> Vec<(&'static str, OsString)> {
        let mut env: Vec<(&'static str, OsString)> = Vec::new();
        let mut set = |name: &'static str, value: &dyn AsRef<OsStr>| env.push((name, value.as_ref().to_owned()));
        let o = |key: &str| self.get(key);
        set("LARP_CACHE_DIR", &root.join("cache"));
        set("LARP_DATA_DIR", &root.join("data"));
        set("LARP_DLSS_PATH", &bin.join("dlss"));
        set("LARP_FSR_PATH", &bin.join("fsr"));
        // The shader-build hold is always named, both of its values: `all` is
        // the engine's default, but the choice made here must reach the
        // engine whatever that default is, and be seen in the options line
        // of system.log (`all` or `drawn`; `Options::parse` saw to it).
        set("LARP_PIPELINE_HOLD", &o("pipeline_hold"));
        for (key, unless, name) in [
            ("frame_rate", "default", "LARP_FRAME_RATE"),
            ("wave_lanes", "default", "LARP_HOST_MAX_WAVE"),
            ("fsr_fg_version", "default", "LARP_FSR_FG_VERSION"),
            ("pipeline_wait", "full", "LARP_PIPELINE_WAIT_MS"),
            ("cpu_cores", "fast", "LARP_CORES"),
            ("compile_threads", "default", "LARP_PRELOAD_THREADS"),
            ("leave_out", "none", "LARP_LEAVE_OUT"),
            ("heap_nonuniform", "default", "LARP_HEAP_NONUNIFORM"),
            ("amd_leave_out", "default", "LARP_AMD_LEAVE_OUT"),
            ("prompts", "auto", "LARP_PROMPTS"),
            ("audio_gain", "default", "LARP_DSP_GAIN"),
        ] {
            // `name` takes the key's value unless it is `unless`.
            if o(key) != unless {
                set(name, &o(key));
            }
        }
        // `name` is `value` when the key is `when`.
        for (key, when, name, value) in [
            ("darner_mouse", "on", "LARP_MNK", "1"),
            ("gpu_debug", "on", "LARP_D3D12_DRED", "1"),
            ("fg_hudless", "off", "LARP_FG_HUDLESS", "0"),
            ("mesh_counts", "exact", "LARP_MESH_COUNTS", "exact"),
            ("defer_discards", "on", "LARP_DEFER_DISCARDS", "1"),
            ("fg_proxy", "on", "LARP_FSR_FG_PROXY", "1"),
            ("game_taa", "keep", "LARP_KEEP_GAME_TAA", "1"),
            ("bindings_only", "on", "LARP_BINDINGS_ONLY", "1"),
            ("antilag2", "on", "LARP_ANTILAG2", "1"),
            ("antilag2", "off", "LARP_ANTILAG2", "0"),
            ("heap_first_lane", "on", "LARP_HEAP_FIRST_LANE", "1"),
            ("heap_first_lane", "off", "LARP_HEAP_FIRST_LANE", "0"),
            ("audio_reverb", "off", "LARP_DSP_CONVOLVE", "0"),
            ("byte_views", "off", "LARP_BYTE_VIEWS", "0"),
        ] {
            if o(key) == when {
                set(name, &value);
            }
        }
        match o("no_live_quads") {
            "default" => {}
            "off" => set("LARP_NO_LIVE_QUADS", &"0"),
            other => set("LARP_NO_LIVE_QUADS", &other),
        }
        if xess {
            set("LARP_XESS_FG", &o("xess_fg"));
            set("LARP_XESS_PATH", &bin.join("xess"));
        }
        if o("shader_replace") == "off" {
            set("LARP_SHADER_REPLACE", &no_replacements(bin));
        }
        env
    }

    /// The arguments of the engine's run.
    pub fn engine_args(&self, title: &Path, series_s: bool, intro: bool) -> Vec<OsString> {
        let mut args: Vec<OsString> = vec!["run".into(), title.into(), "--execute".into()];
        if series_s {
            args.extend(["--console".into(), "series-s".into()]);
        }
        if self.get("stream_budget") != "default" {
            args.extend(["--stream-budget".into(), self.get("stream_budget").into()]);
        }
        args.push("--".into());
        if !intro {
            args.push("-skipToIIS".into());
        }
        args
    }
}

/// The empty folder that stands for "no replacement shaders".
pub fn no_replacements(bin: &Path) -> PathBuf {
    bin.join("shader-replace-none")
}

/// Series S: the game's global illumination is "low" there, whose bounce lighting flickers. The new
/// text of settings.ini with "medium" put in, or `None` when it already names a value.
pub fn series_s_lighting(settings: Option<&str>) -> Option<String> {
    let text = settings.map_or("[picture]\r\n", |t| t.strip_prefix('\u{feff}').unwrap_or(t));
    let named = Regex::new(r"(?im)^\s*global_illumination_quality\s*=").expect("a fixed pattern");
    (!named.is_match(text)).then(|| format!("{}\r\nglobal_illumination_quality = medium\r\n", text.trim_end()))
}

/// Without a command the program is the launcher: `Some(the folder --root names)`. `None`: a command.
pub fn launcher_request(args: &[OsString]) -> Option<Option<PathBuf>> {
    match args {
        [] => Some(None),
        [flag, root] if flag == "--root" => Some(Some(root.into())),
        _ => None,
    }
}

/// `play` also takes the switches as `series-x.cmd` passed them on (`-Intro`, `-SeriesS`).
pub fn old_switches(mut args: Vec<OsString>) -> Vec<OsString> {
    if args.get(1).is_some_and(|c| c == "play") {
        for a in args.iter_mut().skip(2) {
            if a.eq_ignore_ascii_case("-intro") {
                *a = "--intro".into();
            } else if a.eq_ignore_ascii_case("-seriess") {
                *a = "--series-s".into();
            }
        }
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Options, String> {
        Options::parse(&text.lines().map(str::to_owned).collect::<Vec<_>>(), Path::new("options.ini"))
    }

    fn names(o: &Options, xess: bool) -> Vec<String> {
        o.switches(Path::new("r"), Path::new("b"), xess).iter().map(|(k, v)| format!("{k}={}", v.to_string_lossy().replace('\\', "/"))).collect()
    }

    fn os(list: &[&str]) -> Vec<OsString> {
        list.iter().map(|s| (*s).into()).collect()
    }

    #[test]
    fn no_file_gives_the_default_switches() {
        let o = parse("").unwrap();
        assert_eq!(
            names(&o, false),
            [
                "LARP_CACHE_DIR=r/cache",
                "LARP_DATA_DIR=r/data",
                "LARP_DLSS_PATH=b/dlss",
                "LARP_FSR_PATH=b/fsr",
                "LARP_PIPELINE_HOLD=all",
                "LARP_PRELOAD_THREADS=max",
                "LARP_D3D12_DRED=1"
            ]
        );
        assert_eq!(o.engine_args(Path::new("g.exe"), false, false), os(&["run", "g.exe", "--execute", "--", "-skipToIIS"]));
    }

    /// Both values of the shader-build hold reach the engine as `LARP_PIPELINE_HOLD`,
    /// so the choice made in the launcher is always in force.
    #[test]
    fn the_hold_choice_is_always_passed_on() {
        for value in ["all", "drawn"] {
            let o = parse(&format!("pipeline_hold = {value}")).unwrap();
            let list = names(&o, false);
            let held = list.iter().find(|s| s.starts_with("LARP_PIPELINE_HOLD"));
            assert_eq!(held, Some(&format!("LARP_PIPELINE_HOLD={value}")), "{value}");
        }
    }

    #[test]
    fn series_s_intro_and_budget_reach_the_engine() {
        let o = parse("Stream_Budget = 2500 ; eight GB").unwrap();
        assert_eq!(o.engine_args(Path::new("g.exe"), true, true), os(&["run", "g.exe", "--execute", "--console", "series-s", "--stream-budget", "2500", "--"]));
    }

    #[test]
    fn a_typo_or_a_wrong_value_stops_the_start() {
        for bad in ["wave_lane = 32", "wave_lanes", "wave_lanes = 48", "wave_lanes =", "frame_rate = 120", "leave_out = 12", "compile_threads = 33"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert!(parse("# all fine\n\nXESS_FG = 2\nheap_nonuniform = default,0123456789abcdef\naudio_gain = 0.5").is_ok());
    }

    /// Every value the launcher's window can write (ui/app.js) starts the game.
    #[test]
    fn what_the_launcher_writes_is_accepted() {
        for (key, values) in [
            ("heap_first_lane", "default on off"), ("wave_lanes", "default 32 64"), ("fsr_fg_version", "default 3.1 4.0"), ("gpu_debug", "on off"),
            ("pipeline_wait", "full 8 4"), ("cpu_cores", "fast free"), ("compile_threads", "max default"), ("pipeline_hold", "all drawn"),
            ("fg_proxy", "off on"), ("xess_fg", "off 2 3 4"), ("game_taa", "auto keep"), ("fg_hudless", "on off"), ("bindings_only", "off on"),
            ("prompts", "auto keys playstation xbox"), ("frame_rate", "default"), ("darner_mouse", "default"), ("antilag2", "menu"),
        ] {
            for value in values.split(' ') {
                assert!(parse(&format!("{key} = {value}")).is_ok(), "{key} = {value}");
            }
        }
    }

    #[test]
    fn every_key_has_a_rule_and_the_default_passes_it() {
        let o = parse("").unwrap();
        assert_eq!(o.0.len(), RULES.len());
        assert!(RULES.iter().all(|(k, _, _)| o.0.contains_key(k)));
    }

    #[test]
    fn lighting_is_put_in_once() {
        assert_eq!(series_s_lighting(None).unwrap(), "[picture]\r\nglobal_illumination_quality = medium\r\n");
        assert_eq!(series_s_lighting(Some("\u{feff}[picture]\r\na = 1\r\n\r\n")).unwrap(), "[picture]\r\na = 1\r\nglobal_illumination_quality = medium\r\n");
        assert_eq!(series_s_lighting(Some("[picture]\r\n  Global_Illumination_Quality = high\r\n")), None);
    }

    #[test]
    fn a_command_line_is_not_taken_for_the_launcher() {
        assert_eq!(launcher_request(&[]), Some(None));
        assert_eq!(launcher_request(&os(&["--root", "x"])), Some(Some("x".into())));
        for args in [&["run", "g.exe"][..], &["play"], &["--help"], &["zip-logs"], &["--lang", "ru", "config"]] {
            assert_eq!(launcher_request(&os(args)), None, "{args:?}");
        }
        assert_eq!(old_switches(os(&["larp", "play", "-Intro", "-SeriesS"])), os(&["larp", "play", "--intro", "--series-s"]));
        assert_eq!(old_switches(os(&["larp", "run", "g", "--", "-Intro"])), os(&["larp", "run", "g", "--", "-Intro"]));
    }
}

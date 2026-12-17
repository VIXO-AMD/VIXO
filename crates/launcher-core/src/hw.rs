//! The graphics card and the memory: which card the game runs on, and what it can do.

use regex::Regex;
use serde::Serialize;
use std::sync::OnceLock;

/// A video controller as Windows lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Gpu {
    pub name: String,
    pub driver: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hardware {
    pub gpu: String,
    pub driver: String,
    /// Video memory in GB; 0 when unknown.
    pub vram_gb: u32,
    /// RAM in GB; 0 when unknown.
    pub ram_gb: u32,
    /// RAM plus page file, in GB; 0 when unknown.
    pub commit_gb: u32,
    pub is_amd: bool,
    pub is_nvidia: bool,
    pub is_intel: bool,
    /// RX 5000 (RDNA 1) and older cards have no mesh shaders: the game draws no world on them.
    pub no_mesh_shaders: bool,
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).unwrap())
}

/// The card the game runs on: a dedicated one before a CPU's built-in graphics (larp asks Windows for
/// the high-performance adapter; the first one Windows lists can be the built-in one).
pub fn pick_card(all: &[Gpu]) -> Option<&Gpu> {
    static VIRTUAL: OnceLock<Regex> = OnceLock::new();
    static BUILT_IN: OnceLock<Regex> = OnceLock::new();
    let virtual_re = re(&VIRTUAL, r"(?i)Basic|Virtual|Remote");
    let built_in = re(
        &BUILT_IN,
        r"(?i)^(AMD )?Radeon\(TM\) Graphics$|^AMD Radeon Graphics$|Radeon(\(TM\))? [0-9]+M|Vega [0-9]+ Graphics|Intel\(R\) (UHD|HD|Iris|Arc\(TM\) Graphics$)|^Intel\(R\) Graphics",
    );
    let real: Vec<&Gpu> = all.iter().filter(|g| !virtual_re.is_match(&g.name)).collect();
    real.iter().find(|g| !built_in.is_match(&g.name)).or(real.first()).copied()
}

fn gb(kilobytes: u64) -> u32 {
    (kilobytes as f64 / 1_048_576.0).round_ties_even() as u32
}

impl Hardware {
    /// `ram_kb` and `commit_kb` are Windows' TotalVisibleMemorySize and TotalVirtualMemorySize;
    /// `vram_gb` looks the card's video memory up by its name.
    pub fn from_parts(gpus: &[Gpu], ram_kb: u64, commit_kb: u64, vram_gb: impl Fn(&str) -> u32) -> Hardware {
        static AMD: OnceLock<Regex> = OnceLock::new();
        static NVIDIA: OnceLock<Regex> = OnceLock::new();
        static INTEL: OnceLock<Regex> = OnceLock::new();
        static NO_MESH: OnceLock<Regex> = OnceLock::new();
        let card = pick_card(gpus);
        let gpu = card.map_or("unknown".to_owned(), |g| g.name.clone());
        Hardware {
            driver: card.map_or(String::new(), |g| g.driver.clone()),
            vram_gb: card.map_or(0, |g| vram_gb(&g.name)),
            ram_gb: gb(ram_kb),
            commit_gb: gb(commit_kb),
            is_amd: re(&AMD, r"(?i)AMD|Radeon").is_match(&gpu),
            is_nvidia: re(&NVIDIA, r"(?i)NVIDIA|GeForce|RTX|GTX").is_match(&gpu),
            is_intel: re(&INTEL, r"(?i)Intel|Arc").is_match(&gpu),
            no_mesh_shaders: re(&NO_MESH, r"(?i)RX\s*5\d{3}|RX\s*[45]\d0\b|Vega|GTX\s*1\d{3}").is_match(&gpu),
            gpu,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(name: &str) -> Gpu {
        Gpu { name: name.into(), driver: "1.0".into() }
    }

    #[test]
    fn a_dedicated_card_comes_before_the_built_in_one() {
        let all = [g("AMD Radeon(TM) Graphics"), g("NVIDIA GeForce RTX 4070"), g("Microsoft Basic Display Adapter")];
        assert_eq!(pick_card(&all).unwrap().name, "NVIDIA GeForce RTX 4070");
        let all = [g("Intel(R) UHD Graphics 770"), g("AMD Radeon RX 7800 XT")];
        assert_eq!(pick_card(&all).unwrap().name, "AMD Radeon RX 7800 XT");
    }

    #[test]
    fn with_only_a_built_in_card_that_one_is_used() {
        let all = [g("Parsec Virtual Display Adapter"), g("AMD Radeon Graphics")];
        assert_eq!(pick_card(&all).unwrap().name, "AMD Radeon Graphics");
        assert!(pick_card(&[g("Microsoft Remote Display Adapter")]).is_none());
        assert!(pick_card(&[]).is_none());
    }

    #[test]
    fn the_maker_decides_what_is_offered() {
        let h = |name: &str| Hardware::from_parts(&[g(name)], 32 * 1_048_576, 64 * 1_048_576, |_| 16);
        let amd = h("AMD Radeon RX 7900 XTX");
        assert!(amd.is_amd && !amd.is_nvidia && !amd.is_intel && !amd.no_mesh_shaders);
        let nv = h("NVIDIA GeForce RTX 4080");
        assert!(nv.is_nvidia && !nv.is_amd);
        let arc = h("Intel(R) Arc(TM) A770 Graphics");
        assert!(arc.is_intel);
        assert_eq!((amd.ram_gb, amd.commit_gb, amd.vram_gb), (32, 64, 16));
    }

    #[test]
    fn old_cards_have_no_mesh_shaders() {
        let h = |name: &str| Hardware::from_parts(&[g(name)], 0, 0, |_| 8).no_mesh_shaders;
        assert!(h("AMD Radeon RX 5700 XT"));
        assert!(h("AMD Radeon RX 580 Series"));
        assert!(h("AMD Radeon RX Vega 64"));
        assert!(h("NVIDIA GeForce GTX 1660 SUPER"));
        assert!(!h("AMD Radeon RX 6600"));
        assert!(!h("NVIDIA GeForce RTX 2060"));
        assert!(!h("AMD Radeon RX 9070 XT"));
    }

    #[test]
    fn no_card_is_unknown() {
        let h = Hardware::from_parts(&[], 0, 0, |_| 99);
        assert_eq!((h.gpu.as_str(), h.vram_gb, h.ram_gb), ("unknown", 0, 0));
    }

    #[test]
    fn memory_rounds_like_windows_does() {
        assert_eq!(gb(16_777_216), 16);
        assert_eq!(gb(16_300_000), 16);
        assert_eq!(gb(15_900_000), 15);
        assert_eq!(gb(1_572_864), 2); // 1.5 GB: to even
    }
}

//! The bundled font set.
//!
//! Typst carries Libertinus Serif, New Computer Modern and DejaVu Sans Mono
//! inside its binary. This set adds a sans family, CJK, symbols and emoji,
//! so a render needs no system fonts and comes out the same on macOS and Linux.
//!
//! The files are about 42 MB, so they are not in the repository or the
//! binary. `typesetter fonts install` downloads them once from pinned
//! commits and checks each against a SHA-256 recorded here. Rendering never
//! touches the network.

use crate::process;
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const CJK: &str = "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF";
const NOTO: &str = "https://raw.githubusercontent.com/notofonts/notofonts.github.io/265bd13935d6ceead9fd47043e435612dccb7efa/fonts";
const EMOJI: &str = "https://raw.githubusercontent.com/googlefonts/noto-emoji/99701e07d3d1fe1bdbcdb14964547f0fd592966f/2D/fonts";

/// (file name, base URL, path under it, SHA-256). All under the SIL Open Font License.
const FONTS: [(&str, &str, &str, &str); 12] = [
    ("NotoSans-Regular.ttf", NOTO, "NotoSans/hinted/ttf", "478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823"),
    ("NotoSans-Bold.ttf", NOTO, "NotoSans/hinted/ttf", "1df075a380fc7cb898acf64c1f7b3b4dd780de3caa860178bf929de35817a913"),
    ("NotoSans-Italic.ttf", NOTO, "NotoSans/hinted/ttf", "467e3f89eeca4108bb8710a2b9e0cf2281ac56d5b0609211a83776d0505eecb5"),
    ("NotoSans-BoldItalic.ttf", NOTO, "NotoSans/hinted/ttf", "1b602a9d6353be42c91df097a4857b69fa2696f26703d7a33b54a15d87c2622c"),
    ("NotoSansSymbols2-Regular.ttf", NOTO, "NotoSansSymbols2/hinted/ttf", "c4a0a80f0041ce4be81e2478faad22776d23edb98ae3f0d19bd37044820ecf9d"),
    ("NotoSansJP-Regular.otf", CJK, "JP", "dff723ba59d57d136764a04b9b2d03205544f7cd785a711442d6d2d085ac5073"),
    ("NotoSansJP-Bold.otf", CJK, "JP", "1b0edfb500b73a4fa8a4fcaae1bbbd403994e08e73e3e0da37e70d3853f42c5f"),
    ("NotoSansKR-Regular.otf", CJK, "KR", "69975a0ac8472717870aefeab0a4d52739308d90856b9955313b2ad5e0148d68"),
    ("NotoSansKR-Bold.otf", CJK, "KR", "5a6ceb287ed2fc6cfc6213144ebea68cbd94b20fc9eb873d8486493bf02d9bda"),
    ("NotoSansSC-Regular.otf", CJK, "SC", "faa6c9df652116dde789d351359f3d7e5d2285a2b2a1f04a2d7244df706d5ea9"),
    ("NotoSansSC-Bold.otf", CJK, "SC", "c6cb5a93abaa9edc8ee7463b7ebb7f42d618d40e6ed2f7a5371c97b0b64767c0"),
    ("Noto-COLRv1.ttf", EMOJI, "", "b8e25ea68db82f9e4d0aee921f4420be2be39887bd5c893a2ad98710531f9d0c"),
];

/// Families tried after the body font, in order. Japanese comes first, so
/// Han characters shared between languages take their Japanese shapes.
pub(crate) const BUNDLED_FALLBACK: &str =
    "Noto Sans JP,Noto Sans KR,Noto Sans SC,Noto Sans Symbols 2,DejaVu Sans Mono,Noto Color Emoji";

/// Body font families available without system fonts.
pub const BUNDLED_FAMILIES: [&str; 4] =
    ["Libertinus Serif", "Noto Sans", "New Computer Modern", "DejaVu Sans Mono"];

/// Where the bundled fonts live: `TYPESETTER_FONT_DIR`, else
/// `$XDG_DATA_HOME/typesetter/fonts`, else `~/.local/share/typesetter/fonts`.
pub fn default_dir() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(dir) = var("TYPESETTER_FONT_DIR") {
        return Some(dir);
    }
    let data = var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))?;
    Some(data.join("typesetter/fonts"))
}

/// True when every font file is present. Contents are checked at install time, not here.
pub fn is_installed(dir: &Path) -> bool {
    FONTS.iter().all(|(name, ..)| dir.join(name).is_file())
}

/// Names of the font files that are missing from `dir`.
pub fn missing(dir: &Path) -> Vec<&'static str> {
    FONTS
        .iter()
        .map(|(name, ..)| *name)
        .filter(|name| !dir.join(name).is_file())
        .collect()
}

/// Download any font that is missing or fails its checksum. Uses `curl`.
/// Returns the names of the files that were downloaded.
pub fn install(dir: &Path) -> Result<Vec<&'static str>> {
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let mut fetched = Vec::new();
    for (name, base, sub, sha) in FONTS {
        let dest = dir.join(name);
        if dest.is_file() && sha256(&dest)? == sha {
            continue;
        }
        let url = if sub.is_empty() {
            format!("{base}/{name}")
        } else {
            format!("{base}/{sub}/{name}")
        };
        let part = dir.join(format!("{name}.part"));
        process::run(
            Command::new("curl")
                .args(["-sSfL", "--max-time", "300", "-o"])
                .arg(&part)
                .arg(&url),
            b"",
            Duration::from_secs(320),
        )
        .with_context(|| format!("downloading {name}"))?;
        let got = sha256(&part)?;
        if got != sha {
            let _ = std::fs::remove_file(&part);
            bail!("{name}: checksum mismatch (expected {sha}, got {got})");
        }
        std::fs::rename(&part, &dest)?;
        fetched.push(name);
    }
    Ok(fetched)
}

fn sha256(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect())
}

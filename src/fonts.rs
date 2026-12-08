//! The bundled font set.
//!
//! Typst carries Libertinus Serif, New Computer Modern and DejaVu Sans Mono
//! inside its binary. This set adds text and display families, CJK, symbols and emoji,
//! so a render needs no system fonts and comes out the same on macOS and Linux.
//!
//! The files are about 48 MB, so they are not in the repository or the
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

const GOOGLE: &str = "https://raw.githubusercontent.com/google/fonts/1179807583d55291a13604e30b6affd988d08bb4/ofl";

/// (file name to save as, base URL, path under it, SHA-256). All under the SIL Open Font License.
/// The Google Fonts files are variable fonts: one file covers every weight.
const FONTS: [(&str, &str, &str, &str); 24] = [
    ("NotoSans-Regular.ttf", NOTO, "NotoSans/hinted/ttf/NotoSans-Regular.ttf", "478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823"),
    ("NotoSans-Bold.ttf", NOTO, "NotoSans/hinted/ttf/NotoSans-Bold.ttf", "1df075a380fc7cb898acf64c1f7b3b4dd780de3caa860178bf929de35817a913"),
    ("NotoSans-Italic.ttf", NOTO, "NotoSans/hinted/ttf/NotoSans-Italic.ttf", "467e3f89eeca4108bb8710a2b9e0cf2281ac56d5b0609211a83776d0505eecb5"),
    ("NotoSans-BoldItalic.ttf", NOTO, "NotoSans/hinted/ttf/NotoSans-BoldItalic.ttf", "1b602a9d6353be42c91df097a4857b69fa2696f26703d7a33b54a15d87c2622c"),
    ("NotoSansSymbols2-Regular.ttf", NOTO, "NotoSansSymbols2/hinted/ttf/NotoSansSymbols2-Regular.ttf", "c4a0a80f0041ce4be81e2478faad22776d23edb98ae3f0d19bd37044820ecf9d"),
    ("NotoSansJP-Regular.otf", CJK, "JP/NotoSansJP-Regular.otf", "dff723ba59d57d136764a04b9b2d03205544f7cd785a711442d6d2d085ac5073"),
    ("NotoSansJP-Bold.otf", CJK, "JP/NotoSansJP-Bold.otf", "1b0edfb500b73a4fa8a4fcaae1bbbd403994e08e73e3e0da37e70d3853f42c5f"),
    ("NotoSansKR-Regular.otf", CJK, "KR/NotoSansKR-Regular.otf", "69975a0ac8472717870aefeab0a4d52739308d90856b9955313b2ad5e0148d68"),
    ("NotoSansKR-Bold.otf", CJK, "KR/NotoSansKR-Bold.otf", "5a6ceb287ed2fc6cfc6213144ebea68cbd94b20fc9eb873d8486493bf02d9bda"),
    ("NotoSansSC-Regular.otf", CJK, "SC/NotoSansSC-Regular.otf", "faa6c9df652116dde789d351359f3d7e5d2285a2b2a1f04a2d7244df706d5ea9"),
    ("NotoSansSC-Bold.otf", CJK, "SC/NotoSansSC-Bold.otf", "c6cb5a93abaa9edc8ee7463b7ebb7f42d618d40e6ed2f7a5371c97b0b64767c0"),
    ("Noto-COLRv1.ttf", EMOJI, "Noto-COLRv1.ttf", "b8e25ea68db82f9e4d0aee921f4420be2be39887bd5c893a2ad98710531f9d0c"),
    ("Inter.ttf", GOOGLE, "inter/Inter%5Bopsz,wght%5D.ttf", "29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031"),
    ("Inter-Italic.ttf", GOOGLE, "inter/Inter-Italic%5Bopsz,wght%5D.ttf", "acd98e64795781b2058f07b18475e0ecee2a0fe2b42a49e2f9e37d0d6bf66ce6"),
    ("SourceSerif4.ttf", GOOGLE, "sourceserif4/SourceSerif4%5Bopsz,wght%5D.ttf", "97b2d4da6e3cb494b5a1e66ae176914d852ccabef49e0c02c0df25f3e39aca0b"),
    ("SourceSerif4-Italic.ttf", GOOGLE, "sourceserif4/SourceSerif4-Italic%5Bopsz,wght%5D.ttf", "15fbc7e4679489a501998c3669272637a6646388ef7e4bd77eebb5bf967a1f42"),
    ("Fraunces.ttf", GOOGLE, "fraunces/Fraunces%5BSOFT,WONK,opsz,wght%5D.ttf", "177ff6c0f14e5550a3c624247cd1189611d4eb65d000b14944c63d967958abbb"),
    ("Fraunces-Italic.ttf", GOOGLE, "fraunces/Fraunces-Italic%5BSOFT,WONK,opsz,wght%5D.ttf", "b24448c43702fac4ee856781d461a0dfba8d8e594b6e8e190234b75fed2c0e01"),
    ("IBMPlexSans.ttf", GOOGLE, "ibmplexsans/IBMPlexSans%5Bwdth,wght%5D.ttf", "3b031aa4216174205bd8471f88a49b91f093169e9e87bd5262242bc5967fe2e3"),
    ("IBMPlexSans-Italic.ttf", GOOGLE, "ibmplexsans/IBMPlexSans-Italic%5Bwdth,wght%5D.ttf", "0b94c5e981993764db32bf9c610ecc60cbd34ad77ec2f10ba03c64ab75124d8e"),
    ("SpaceGrotesk.ttf", GOOGLE, "spacegrotesk/SpaceGrotesk%5Bwght%5D.ttf", "acad6de1fc93436f5c0f1f4137751ef04f1aea3063e7036535970ffcfbd79f72"),
    ("JetBrainsMono.ttf", GOOGLE, "jetbrainsmono/JetBrainsMono%5Bwght%5D.ttf", "48715a42ec242c21e9f02692891e147d022299a52e48d5e413e1a942193ffeda"),
    ("JetBrainsMono-Italic.ttf", GOOGLE, "jetbrainsmono/JetBrainsMono-Italic%5Bwght%5D.ttf", "85ae2a5cd3f56baf1ce1c21a851322c58e3d8fbe8e8ad4a4d090a820dd7fe558"),
    ("DMSerifDisplay-Regular.ttf", GOOGLE, "dmserifdisplay/DMSerifDisplay-Regular.ttf", "8cc3643535edf039aa5d95440a8542735e9197e4f4b8d9303e980fefbf5ab616"),
];

/// Families tried after the body font, in order. Japanese comes first, so
/// Han characters shared between languages take their Japanese shapes.
pub(crate) const BUNDLED_FALLBACK: &str =
    "Noto Sans JP,Noto Sans KR,Noto Sans SC,Noto Sans Symbols 2,DejaVu Sans Mono,Noto Color Emoji";

/// Body font families available without system fonts.
pub const BUNDLED_FAMILIES: [&str; 11] = [
    "Libertinus Serif",
    "Source Serif 4",
    "Fraunces",
    "DM Serif Display",
    "New Computer Modern",
    "Inter",
    "IBM Plex Sans",
    "Space Grotesk",
    "Noto Sans",
    "JetBrains Mono",
    "DejaVu Sans Mono",
];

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
        let url = format!("{base}/{sub}");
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

use crate::card::Card;
use std::path::{Path, PathBuf};

// One file from the internet, in the shape TCursor fetches others in. INVARIANT: the address names one fixed
// version, and size and hash are of that one.
#[derive(Debug)]
pub struct File {
    pub url: &'static str,
    // Its place in the folder: a file, or for a zip the folder it is unpacked into.
    pub to: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

#[derive(Debug)]
pub struct Pack {
    pub key: &'static str,
    pub files: &'static [File],
}

pub const LLAMA: &str = "llama";

macro_rules! holo {
    ($repo:literal, $name:literal, $bytes:literal, $sha:literal) => {
        File {
            url: concat!("https://huggingface.co/mradermacher/", $repo, "/", $name),
            to: concat!("eyes/", $name),
            bytes: $bytes,
            sha256: $sha,
        }
    };
}

const PROGRAM: File = File {
    url: "https://github.com/ggml-org/llama.cpp/releases/download/b13747/llama-b13747-bin-win-vulkan-x64.zip",
    to: LLAMA,
    bytes: 31_199_959,
    sha256: "d59fc922d5e0a133ea489d1167b1887c5b1e890160aa5a9b499b4d7e013b6b62",
};

// For cards with 8 GB.
pub static SMALL: Pack = Pack {
    key: "eyes",
    files: &[
        PROGRAM,
        holo!(
            "Holo-3.1-4B-GGUF/resolve/72283b3ae666b79a6408dfa69d8b38643dac7fa8",
            "Holo-3.1-4B.Q6_K.gguf",
            3_985_528_864,
            "a6598074eab4ca77f6e2452f2dc6a0a545ab890dbb7fd9fbcc99ee3426b0754d"
        ),
        holo!(
            "Holo-3.1-4B-GGUF/resolve/72283b3ae666b79a6408dfa69d8b38643dac7fa8",
            "Holo-3.1-4B.mmproj-f16.gguf",
            672_424_256,
            "4eca6e6633c5384c4f6e220e1076fd6b96c53bc75baf421c553a8d8ba9649f5f"
        ),
    ],
};

// For cards with 16 GB.
pub static LARGE: Pack = Pack {
    key: "eyes-large",
    files: &[
        PROGRAM,
        holo!(
            "Holo-3.1-9B-GGUF/resolve/ce69b76eaf72ddb71d270ee708d1c094b3dac346",
            "Holo-3.1-9B.Q6_K.gguf",
            7_359_260_576,
            "08a8a32c8c2088495c68601ee661404bcd3812fe67c1dd96592c7eb387a9cff2"
        ),
        holo!(
            "Holo-3.1-9B-GGUF/resolve/ce69b76eaf72ddb71d270ee708d1c094b3dac346",
            "Holo-3.1-9B.mmproj-f16.gguf",
            918_166_624,
            "429fdd3e23b263b2653570fcd1a9aba856aa67a2018565ab05eea517ec9ce6af"
        ),
    ],
};

// Where what is fetched lies, the same folder that other models of TCursor use.
pub fn folder() -> PathBuf {
    let own = crate::settings::store::config_path();
    own.parent().unwrap_or(&own).join("TCursor making")
}

fn there(folder: &Path, f: &File) -> bool {
    match f.url.ends_with(".zip") {
        true => folder.join(f.to).is_dir(),
        false => std::fs::metadata(folder.join(f.to)).is_ok_and(|m| m.len() == f.bytes),
    }
}

// What a model takes on the card in MiB: its weights, and what it remembers of the pictures it has seen.
const BESIDE: u32 = 1700;

fn takes(p: &Pack) -> u32 {
    let weights = p.files.iter().filter(|f| f.to.ends_with(".gguf"));
    (weights.map(|f| f.bytes).sum::<u64>() >> 20) as u32 + BESIDE
}

// The first one for which there is room now. Where there is room for none it is the last, the smallest, and part
// of it then works on the processor.
fn fitting(all: &[&'static Pack], card: Option<Card>) -> Option<&'static Pack> {
    let fits = |p: &&'static Pack| card.is_none_or(|c| c.room() >= takes(p));
    all.iter().copied().find(fits).or(all.last().copied())
}

// Of those that are there completely the better one that fits.
pub fn best(folder: &Path, card: Option<Card>) -> Option<&'static Pack> {
    let whole = |p: &&'static Pack| p.files.iter().all(|f| there(folder, f));
    let all: Vec<_> = [&LARGE, &SMALL].into_iter().filter(whole).collect();
    fitting(&all, card)
}

pub fn installed(folder: &Path) -> Option<&'static Pack> {
    best(folder, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eyes_that_fit_are_opened() {
        let of = |all: &[&'static Pack], free| {
            let card = Card {
                all: 16 * 1024,
                free,
            };
            fitting(all, Some(card)).map(|p| p.key)
        };
        assert_eq!(of(&[], 16_000), None);
        assert_eq!(of(&[&SMALL], 900), Some(SMALL.key));
        assert_eq!(of(&[&LARGE, &SMALL], 15_000), Some(LARGE.key));
        assert_eq!(of(&[&LARGE, &SMALL], 11_000), Some(SMALL.key));
        assert_eq!(of(&[&LARGE, &SMALL], 900), Some(SMALL.key));
        assert_eq!(fitting(&[&LARGE, &SMALL], None).unwrap().key, LARGE.key);
    }
}

use crate::packs::{self, File, Pack};
use crate::settings::captions::CaptionStyle;
use std::path::PathBuf;

#[derive(Debug)]
pub struct ModelSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub multilingual: bool,
    // The model itself comes first in it.
    pub pack: &'static Pack,
}

macro_rules! ggml {
    ($repo:literal, $name:literal, $bytes:literal, $sha:literal) => {
        File {
            url: concat!("https://huggingface.co/", $repo, "/resolve/main/", $name),
            to: concat!("whisper/", $name),
            bytes: $bytes,
            sha256: $sha,
            holds: "",
        }
    };
}

// Hears where somebody speaks at all.
const VOICE: File = ggml!(
    "ggml-org/whisper-vad",
    "ggml-silero-v5.1.2.bin",
    885_098,
    "29940d98d42b91fbd05ce489f3ecf7c72f0a42f027e4875919a28fb4c04ea2cf"
);

macro_rules! whisper {
    ($key:literal, $name:literal, $bytes:literal, $sha:literal) => {
        Pack {
            key: $key,
            files: &[ggml!("ggerganov/whisper.cpp", $name, $bytes, $sha), VOICE],
            needs: &[],
        }
    };
}

pub static TINY_EN: Pack = whisper!(
    "captions-tiny-en",
    "ggml-tiny.en.bin",
    77_704_715,
    "921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f"
);
pub static BASE_EN: Pack = whisper!(
    "captions-base-en",
    "ggml-base.en.bin",
    147_964_211,
    "a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002"
);
pub static SMALL_EN: Pack = whisper!(
    "captions-small-en",
    "ggml-small.en.bin",
    487_614_201,
    "c6138d6d58ecc8322097e0f987c32f1be8bb0a18532a3f88f734d1bbf9c41e5d"
);
pub static BASE: Pack = whisper!(
    "captions-base",
    "ggml-base.bin",
    147_951_465,
    "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe"
);

pub static MODELS: [ModelSpec; 4] = [
    ModelSpec {
        id: "tiny.en",
        label: "Tiny (English)",
        multilingual: false,
        pack: &TINY_EN,
    },
    ModelSpec {
        id: "base.en",
        label: "Base (English)",
        multilingual: false,
        pack: &BASE_EN,
    },
    ModelSpec {
        id: "small.en",
        label: "Small (English)",
        multilingual: false,
        pack: &SMALL_EN,
    },
    ModelSpec {
        id: "base",
        label: "Base (multilingual)",
        multilingual: true,
        pack: &BASE,
    },
];

pub fn find(id: &str) -> Option<&'static ModelSpec> {
    MODELS.iter().find(|m| m.id == id)
}

// Where nobody speaks nothing is heard with it. Without it that is sometimes made up.
pub fn vad_path() -> Option<PathBuf> {
    let folder = packs::folder();
    packs::there(&folder, &VOICE).then(|| folder.join(VOICE.to))
}

pub fn model_path(id: &str) -> PathBuf {
    let file = find(id).map_or("unknown.bin", |m| m.pack.files[0].to);
    packs::folder().join(file)
}

pub fn is_installed(id: &str) -> bool {
    find(id).is_some_and(|m| packs::there(&packs::folder(), &m.pack.files[0]))
}

pub fn resolve_model(style: &CaptionStyle) -> Result<&'static ModelSpec, String> {
    let m = find(&style.model).ok_or_else(|| {
        format!(
            "Unknown caption model {:?}. Pick one from the Captions panel.",
            style.model
        )
    })?;
    if style.language == "auto" && !m.multilingual {
        return Err(format!("{} only transcribes English. Switch the model to Base (multilingual) to detect the language automatically.", m.label));
    }
    Ok(m)
}

#[cfg(test)]
#[path = "models_tests.rs"]
mod tests;

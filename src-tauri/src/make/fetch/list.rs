// One file from the internet. INVARIANT: the address names one fixed version, and size and hash are of
// that one, so that nothing else can ever get onto the computer.
#[derive(Debug)]
pub struct File {
    pub url: &'static str,
    // Its place in the folder: a file, or for a zip the folder it is unpacked into.
    pub to: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

impl File {
    pub fn zip(&self) -> bool {
        self.url.ends_with(".zip")
    }
}

// Everything that one kind of making needs on this computer.
#[derive(Debug)]
pub struct Pack {
    pub key: &'static str,
    pub files: &'static [File],
}

pub const SD: &str = "sd";
pub const KLEIN: &str = "pictures/flux-2-klein-4b-Q4_0.gguf";
pub const WORDS: &str = "pictures/Qwen3-4B-Q4_K_M.gguf";
pub const VAE: &str = "pictures/flux2-vae.safetensors";
pub const VISION: &str = "vision";
pub const BIREFNET: &str = "pictures/BiRefNet-lite-F16.gguf";
pub const TRELLIS: &str = "trellis";
// The program looks for its weights by name in one folder.
pub const SOLID: &str = "models";
pub const AUDIO: &str = "audio";
pub const PHONON: &str = "voices/phonon-31m-en-q8_0.gguf";
pub const QWEN: &str = "voices/qwen3-tts-12hz-1.7b-customvoice-q8_0.gguf";

pub static PICTURES: Pack = Pack {
    key: "pictures",
    files: &[
        File {
            url: "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1352-400a530/sd-master-400a530-bin-win-vulkan-x64.zip",
            to: SD,
            bytes: 23_999_917,
            sha256: "8deed846e8ca3d3aff009f64bbde37b23719b9484e8fd091382640bfecce694a",
        },
        File {
            url: "https://github.com/Acly/vision.cpp/releases/download/v0.3.0/visioncpp-windows-x64-0.3.0.zip",
            to: VISION,
            bytes: 15_470_513,
            sha256: "2d2d424da8b835f15e86bbda69892eaa5d4eb362b104e7e9cf108f83b1b52e26",
        },
        File {
            url: "https://huggingface.co/Acly/BiRefNet-GGUF/resolve/4f6018e2f35cedf26c8ddf0fec1475252f8ba280/BiRefNet-lite-F16.gguf",
            to: BIREFNET,
            bytes: 88_647_936,
            sha256: "7b5397a2c98d66677f8f74317774bbeac49dbb321b8a3dc744af913db71d4fa5",
        },
        File {
            url: "https://huggingface.co/Comfy-Org/flux2-klein-4B/resolve/5b3abca5c0dc1ecd4eaf3340868d09063fc1c965/split_files/vae/flux2-vae.safetensors",
            to: VAE,
            bytes: 336_211_292,
            sha256: "868fe7b343cc8f3a19dbcfcafbc3d5f888802be3f89bd81b65b3621a066ce8f3",
        },
        File {
            url: "https://huggingface.co/leejet/FLUX.2-klein-4B-GGUF/resolve/3b1f5a9dc3abb32238b053aeb3d823c30afdacbd/flux-2-klein-4b-Q4_0.gguf",
            to: KLEIN,
            bytes: 2_460_378_560,
            sha256: "d1023499ef3f2f82ff7c50e6778495195c1b6cc34835741778868428111f9ff4",
        },
        File {
            url: "https://huggingface.co/unsloth/Qwen3-4B-GGUF/resolve/22c9fc8a8c7700b76a1789366280a6a5a1ad1120/Qwen3-4B-Q4_K_M.gguf",
            to: WORDS,
            bytes: 2_497_281_312,
            sha256: "f6f851777709861056efcdad3af01da38b31223a3ba26e61a4f8bf3a2195813a",
        },
    ],
};

macro_rules! solid {
    ($name:literal, $bytes:literal, $sha:literal) => {
        File {
            url: concat!(
                "https://huggingface.co/ilintar/trellis2-gguf/resolve/b351a711f70feb136c98297c501a69b28586e594/q4/",
                $name
            ),
            to: concat!("models/", $name),
            bytes: $bytes,
            sha256: $sha,
        }
    };
}

pub static MODELS: Pack = Pack {
    key: "models",
    files: &[
        File {
            url: "https://github.com/pwilkin/trellis.cpp/releases/download/v0.8.1/trellis-vulkan-windows-x64.zip",
            to: TRELLIS,
            bytes: 14_131_887,
            sha256: "d6c70678635f5367f9aa93261e9310e7c0c327ca8395399cf2ef869ccc2e72ba",
        },
        solid!(
            "ss_dec.gguf",
            147_379_392,
            "2790b5eecb261cc877d9bf175ce2bd6dd48cd65be8c042c5f5bc023dfca01cf7"
        ),
        solid!(
            "dinov3.gguf",
            172_662_976,
            "6473cf96fd275bf84f5cc0556975a2abaa10b641e4a07101dcad561df1917ef2"
        ),
        solid!(
            "ss_flow.gguf",
            730_496_672,
            "a43c6393ee4a763a03e382de750d4f62752bacf969940442fd856230e62b88c2"
        ),
        solid!(
            "shape_flow_512.gguf",
            730_520_576,
            "de7b87a92280035258c94314258e3b8314de39e5f001eac1ada0b4087785fb63"
        ),
        solid!(
            "tex_flow_512.gguf",
            730_548_224,
            "fff7bca6418ad607b8b9ff24034ff63f591d0a9b72f308960bffd6f5cd17390b"
        ),
        solid!(
            "tex_dec.gguf",
            845_414_272,
            "20b208e402db907c6800dd4ad486a0d6e927e4511a6ff87fb51049794988927b"
        ),
        solid!(
            "shape_dec.gguf",
            845_423_552,
            "79a52ddfed3454f724683940c11cfbfcf76c427ab3b7fdeb4c3cfc6d26647de4"
        ),
    ],
};

macro_rules! phonon {
    ($name:literal, $id:literal, $sha:literal) => {
        File {
            url: concat!(
                "https://huggingface.co/gradium/phonon-voices/resolve/6eb682034a8b7ddf8b0cc14664975b93f1bcb403/voices/",
                $id,
                ".safetensors"
            ),
            to: concat!("voices/", $name, ".safetensors"),
            bytes: 256_136,
            sha256: $sha,
        }
    };
}

pub static VOICES: Pack = Pack {
    key: "voices",
    files: &[
        File {
            url: "https://github.com/0xShug0/audio.cpp/releases/download/v0.9.9/audio-v0.9.9-bin-windows-x64-vulkan-portable.zip",
            to: AUDIO,
            bytes: 59_411_087,
            sha256: "99e8a05111441e504b9c3df7a4f8c4a3d79abc3fd2c4ea14e50d09e11718295f",
        },
        File {
            url: "https://huggingface.co/gradium/phonon-31m-en-audiocpp/resolve/55e1eabdb970e2bc5e8e5578f80798f0487ea5fa/phonon-31m-en-q8_0.gguf",
            to: PHONON,
            bytes: 85_204_768,
            sha256: "0545ad0c500015477b4fbef004810d8d1ba6aca5ccc7cbcde1dc9c7ba9556b05",
        },
        phonon!(
            "hugh",
            "YyKcxPG7iIgS3jsK",
            "3169d74b47a54d1eb15e4c243f56393abe9fe90c7e1c308ecf96ee67618b152a"
        ),
        phonon!(
            "bryony",
            "gfP44RlHwr2kEwk7",
            "bcc207a73b7885e45b49ab633d3377a10158292e3a7cef9cd6764ad107f1cb9b"
        ),
        phonon!(
            "everly",
            "vjFyp2BcCyTlUmYb",
            "958ea94da14f46dd48c7f64adac11ed2ad2aa45f7ccd165dfebab5272664402e"
        ),
        phonon!(
            "harper",
            "4SZHfMpw-p46Ywgs",
            "6b3da6e2d796a20c51af892c482bd6509fb88267a221aff83c870843dee2a123"
        ),
        phonon!(
            "preston",
            "qIxlZ7Ei8KvWlyQH",
            "6e04b84d3ae8751b22bca0a4f63936f9cb648f4f2182b2d0788071ea1c0b68a1"
        ),
    ],
};

// Speaks with the program of the pack above.
pub static EXPRESSIVE: Pack = Pack {
    key: "expressive",
    files: &[File {
        url: "https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/b0cc520b36ebcf0434a97184224a670677379895/Qwen3-TTS-12Hz-1.7B-CustomVoice-GGUF/qwen3-tts-12hz-1.7b-customvoice-q8_0.gguf",
        to: QWEN,
        bytes: 2_817_055_200,
        sha256: "c8ac3f94b6e73f137c0e7ecc9270bc8faec7a476ff799b87e48844d1d0987ac3",
    }],
};

pub static ALL: [&Pack; 4] = [&PICTURES, &MODELS, &VOICES, &EXPRESSIVE];

pub fn named(key: &str) -> Option<&'static Pack> {
    ALL.into_iter().find(|p| p.key == key)
}

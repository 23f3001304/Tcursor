// One file from the internet. INVARIANT: the address names one fixed version, and size and hash are of
// that one, so that nothing else can ever get onto the computer.
#[derive(Debug)]
pub struct File {
    pub url: &'static str,
    // Its place in the folder: a file, or for a zip the folder it is unpacked into.
    pub to: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    // For a zip: the library in it that is needed. A virus scanner may take it away again.
    pub holds: &'static str,
}

impl File {
    pub fn zip(&self) -> bool {
        !self.holds.is_empty()
    }
}

#[derive(Debug)]
pub struct Pack {
    pub key: &'static str,
    pub files: &'static [File],
}

// The program that runs the models, and the part of it that works on the graphics card.
pub const RUNTIME: &str = "runtime";
pub const RUNTIME_LIBRARY: &str = "onnxruntime.dll";
pub const CARD: &str = "card";
pub const CARD_LIBRARY: &str = "onnxruntime_providers_webgpu.dll";
pub const ENCODER: &str = "things/vision_encoder.onnx";
pub const DECODER: &str = "things/mask_decoder.onnx";
pub const ATTENTION: &str = "things/memory_attention.onnx";
pub const MEMORY: &str = "things/memory_encoder.onnx";
pub const AGES: &str = "things/pointer_tpos.onnx";
pub const CONSTANTS: &str = "things/constants.json";
pub const PEOPLE: &str = "people/matting_landscape.onnx";

macro_rules! thing {
    ($name:literal, $to:expr, $bytes:literal, $sha:literal) => {
        File {
            url: concat!(
                "https://huggingface.co/diffusionstudio/sam2.1-small-video-onnx-fp16/resolve/927ecec6e6ae2727d0af7720eefdb07f2efe4689/",
                $name
            ),
            to: $to,
            bytes: $bytes,
            sha256: $sha,
            holds: "",
        }
    };
}

// Everything that finds objects: ONNX Runtime (MIT), SAM 2.1 small (Apache 2.0) and Longpipe xl (MIT).
pub static FINDING: Pack = Pack {
    key: "finding",
    files: &[
        File {
            url: "https://files.pythonhosted.org/packages/6f/ee/a776ccc71ba54de3739c20c7c815d9695c55db1d08e2b3c621452676c23f/onnxruntime-1.32.0-cp313-cp313-win_amd64.whl",
            to: RUNTIME,
            bytes: 16_697_937,
            sha256: "c7f9aa98036ba2a47aa041a4a8c6d0a1f7bfe1bde44c131dcd15ce334f2f148d",
            holds: RUNTIME_LIBRARY,
        },
        File {
            url: "https://files.pythonhosted.org/packages/0e/12/25312b2220bdf969a6cdc937e0faad9d6456cadbd602e88bced36f1011af/onnxruntime_ep_webgpu-0.6.0-py3-none-win_amd64.whl",
            to: CARD,
            bytes: 18_122_790,
            sha256: "00853e242f74f4b9072e1620bce9222547c2f988265eb674b5749680c8d62fb9",
            holds: CARD_LIBRARY,
        },
        thing!(
            "onnx/vision_encoder.onnx",
            ENCODER,
            83_679_474,
            "fb570036f5afac59ef20848958b075c84da746e333efd863104d94604652efc4"
        ),
        thing!(
            "onnx/mask_decoder.onnx",
            DECODER,
            8_910_345,
            "999b3b47bf2e924d522ed6cc011fa2c9b651754cc07895eb0da16a28a5ce7c4d"
        ),
        thing!(
            "onnx/memory_attention.onnx",
            ATTENTION,
            16_175_204,
            "6666be8ca502b5c16e9a113d3d3934996d32f27e93bee5e66a8317fcceec9985"
        ),
        thing!(
            "onnx/memory_encoder.onnx",
            MEMORY,
            2_807_884,
            "f36324e383dbf21fcd549169aedf698db00c307fd9a49538c0e5f0aa168e4f99"
        ),
        thing!(
            "onnx/pointer_tpos.onnx",
            AGES,
            34_228,
            "f9c1b36e0aa9dc6b7c05b02a8fdaa17cc671d967ffcacc14fcd3177e65ec25e9"
        ),
        // Its hash is published nowhere: this is the file as it was looked at on 2026-12-28.
        thing!(
            "constants.json",
            CONSTANTS,
            9_820,
            "09397f7251c159b64a2d581cc3ea0dbb3cf720c2e60777cb14e244405ed1c305"
        ),
        File {
            url: "https://huggingface.co/Longpipe/longpipe/resolve/521aefefe13e238aeb8bab0916e6dfe2456bbdd1/onnx/xl/matting_landscape.onnx",
            to: PEOPLE,
            bytes: 29_198_204,
            sha256: "9ee02f5a73df90d5b62af667eaf57ca85a4065e7fe676e845d4a28d410f56daa",
            holds: "",
        },
    ],
};

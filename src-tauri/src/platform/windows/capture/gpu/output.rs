use super::frames::EncoderSpec;
use super::record::target_bitrate;
use anyhow::Context;
use std::path::Path;
use wgc_windows::core::{Result as WinResult, GUID, HSTRING};
use wgc_windows::Foundation::PropertyValue;
use wgc_windows::Media::MediaProperties::{
    ContainerEncodingProperties, MediaEncodingProfile, VideoEncodingProperties,
};
use wgc_windows::Storage::Streams::IRandomAccessStream;
use wgc_windows::Storage::{FileAccessMode, StorageFile, StorageOpenOptions};

// MF_TRANSCODE_CONTAINERTYPE and MFTranscodeContainerType_FMPEG4. An ordinary MP4 gets its index at
// the very end, so a recording cut off by a crash could not be read at all. Written in pieces, it can
// be read up to the last piece, about a third of a second before the end.
const CONTAINER: GUID = GUID::from_u128(0x150ff23f_4abc_478b_ac4f_e1916fba1cca);
const IN_PIECES: GUID = GUID::from_u128(0x9ba876f1_419f_4b77_a1e0_35959d9d4004);

#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub codec: &'static str,
    pub hardware: bool,
}

pub const HEVC: Kind = Kind {
    codec: "HEVC",
    hardware: true,
};

// The card refuses H.264 wider than 4096 but takes HEVC, and refuses both when other programs
// already use all the encoders it has. The last one runs on the processor.
pub const KINDS: [Kind; 3] = [
    Kind {
        codec: "H264",
        hardware: true,
    },
    HEVC,
    Kind {
        codec: "H264",
        hardware: false,
    },
];

pub fn profile(
    kind: Kind,
    spec: &EncoderSpec,
    (w, h): (u32, u32),
) -> WinResult<MediaEncodingProfile> {
    let video = VideoEncodingProperties::new()?;
    video.SetSubtype(&HSTRING::from(kind.codec))?;
    video.SetBitrate(target_bitrate(w, h))?;
    video.SetWidth(w)?;
    video.SetHeight(h)?;
    video.FrameRate()?.SetNumerator(spec.fps)?;
    video.FrameRate()?.SetDenominator(1)?;
    video.PixelAspectRatio()?.SetNumerator(1)?;
    video.PixelAspectRatio()?.SetDenominator(1)?;
    let container = ContainerEncodingProperties::new()?;
    container.SetSubtype(&HSTRING::from("MPEG4"))?;
    let pieces = PropertyValue::CreateGuid(IN_PIECES)?;
    container.Properties()?.Insert(CONTAINER, &pieces)?;
    let all = MediaEncodingProfile::new()?;
    all.SetVideo(&video)?;
    all.SetAudio(None)?;
    all.SetContainer(&container)?;
    Ok(all)
}

pub fn create(path: &str) -> anyhow::Result<IRandomAccessStream> {
    let path = std::path::absolute(Path::new(path))?;
    std::fs::File::create(&path).with_context(|| format!("create {}", path.display()))?;
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.get()?;
    // `keep::files::settle` opens the growing file as well, to put it on the disk.
    let shared = StorageOpenOptions::AllowReadersAndWriters;
    let out = file.OpenWithOptionsAsync(FileAccessMode::ReadWrite, shared)?;
    Ok(out.get()?)
}

# src-tauri/src/platform/windows/capture/gpu/mod.rs

MODULE OVERVIEW: The default Windows recording path. WGC hands each frame's D3D11 surface straight to a Media Foundation encoder with no GPU->CPU readback, which is what cures game-capture lag; the recorded `video.mp4` is the raw full-res intermediate the export re-composites, and the per-frame capture times collected here become `sync.json`. One responsibility per file, because the callback, the encoder settings, the mid-take handover and the resize fit all grew past one file: `record` starts and stops a capture, `frames` is the callback, `encoder` writes the file from the pictures in `pool`, `restart` moves a live encode onto another target, and `fit` + `chain` scale a resized capture into the encoder's fixed canvas.

Declaration-only. Everything below is reached as `gpu::record::*`, `gpu::frames::*` and so on; `capture/mod.rs` names only `record` and `frames`.

## record

Capture lifecycle. Key items: `GpuRecorder` (control handle + shared frame timestamps), `GpuStart` (its start config), `start_capture` (resolves a `TargetId` to a monitor or window and launches), `target_bitrate`.

## frames

The WGC frame callback. Key items: `Cap` (the `GraphicsCaptureApiHandler` - builds the encoder from the first frame's own size, rebases each frame's PTS onto the recording clock, fits a later-resized frame into that fixed size, and reports an OS-closed capture), `CapFlags`, `EncoderSpec`, `FrameTimes`, `record_if_encoded`.

## encoder

The video encoder: opens the first kind that works, takes one picture at a time, and never waits for ever. Key items: `Encoder`.

## output

What the encoder writes. Key items: `Kind`, `KINDS`, `profile`, `create`.

## pool

Reusable pictures on the graphics card. Key items: `Pool`, `Picture`.

## restart

Moving a running capture onto another display or window mid-take without restarting the encoder. Key items: `EncoderSeed`, `Cap::take_seed`, `GpuRecorder::restart`.

## fit

The resize fit: one persistent D3D11 canvas at the encoder's size, with the D3D11 video processor scaling every differently-sized capture frame into it. Key items: `FrameFit`, `Scaler`, `texture`, `RATE`.

## chain

The video-processor objects for one source size: the processor, its input and output views and the staging texture, configured with the letterbox rect `session::record::frame_fit::letterbox` computes. Key item: `Chain`.

### Used by

- `platform/windows/capture/mod.rs` - `start_video` and `VideoSink::switch` drive `record` and `restart`; `VideoSink::Dead` holds a `frames::FrameTimes`.

## hold

Sends the last frame again while the screen stands still, and up to the moment of the Stop. Key items: `Cap::beat`, `Cap::hold`, `Cap::close`.

## watch

Notices an encoder that no longer takes frames, so neither the take nor the Stop can hang on it. Key items: `SendWatch`, `guard`, `finish_or_give_up`.

## size

Decides when a changed frame size is worth telling. Key item: `SizeWatch`.

# src-tauri/src/export/mod.rs

The `export` module is the render pipeline that turns a raw recording plus an `edit.json` plan into the final `final.mp4`. The high-level flow is: decode raw frames from ffmpeg - nv12 for both the screen and the webcam (`ffio`, `timeline`) -> resolve the virtual camera and per-frame scene geometry (`autozoom`, `camera`, `scene`, `layout`) -> composite background, screen panel, webcam panel, effects and the word and pointer layers in one engine, on the GPU or in software (`gpu`, `color`, `composite`) -> the layers come from the cursor code (`cursor`, `cursorset`, `cursordraw`) and the click, spotlight and video effects (`fx_state`, `fxdraw`, `fx_gpu`, `clickdraw`, `spotdraw`, `videodraw`, `clickfx`, `caption`) -> encode, with the audio mixed beside it (`encode`, `audio_mux`). Shared pure-data foundations span the whole stack: `types` holds every value type (colors, camera, geometry), `coordmap` provides all coordinate-space conversions, and `easing` supplies the interpolation curve used by camera animation and layout transitions. The edit doc is read in by `fromedit` and re-anchored into the active screen panel by `layout`; manual hold-zoom and auto-zoom regions are produced by `manual` and `autozoom` respectively. The main entry point is `exporter::export`, wired to the Tauri frontend by `run`.

## types

Shared pure-data types for the entire pipeline with no methods beyond `Default`. Key items: `Rgb` (24-bit color), `FramePoint` (sub-pixel position), `RectF` (float axis-aligned rectangle), `Camera` (zoom center + scale), `Easing` (interpolation curve variant), `ZoomConfig` (all click-zoom tunables), `ZoomRegion` (one resolved zoom event), `Background` (gradient/solid/image enum), `Layout` (output canvas and screen panel geometry), `OverlayShape`, `OverlayPos`, `OverlayLayout` (webcam overlay parameters).

## settings

Export output settings the user chooses in `ExportDialog` (frontend), independent of `edit.json`. Key items: `Resolution` (output SIZE preset - short-edge px, or `Source`), `Fps` (output frame rate, `F30`/`F60`/`Source`), `Format` (container/codec - `Mp4`/`WebM`/`Gif`), `ExportSettings` (the four fields together; `Default` reproduces today's export), `Layout::rescale_to_resolution` (extends `types::Layout`, called from `Layout::resolve`).

## easing

Single stateless function mapping a normalized time value through a curve. Key items: `ease(e, t)` - clamps `t` to 0..1 and applies the curve selected by `Easing` (Linear, Smooth cubic, Spring).

## coordmap

All coordinate-space conversions used by every subsystem, pure with no state. Key items: `to_frame` (global screen -> frame-local), `inset_rect` (aspect-fitted screen panel rect in output pixels), `corner_radius` (clamped corner radius), `to_base` (frame pixel -> composited base), `to_panel` (frame pixel -> any panel rect), `crop` (zoom crop rectangle), `project` (base output pixel -> zoomed output pixel).

## camera

Stateful virtual camera that exponentially damps zoom scale and pan center toward per-frame setpoints derived from zoom regions and cursor position. Key items: `CameraSim` struct, `CameraSim::new(frame_w, frame_h)`, `CameraSim::step(t_ms, cursor, regions, cfg)` - returns a `Camera` for the frame.

## gpu

The frame engine. `engine` draws a frame with wgpu and `cpu` is the software twin; `device` holds the process-global device, `stage` picks the engine and carries frames through it, `frame` and `layer` are the pixel types. See `gpu/mod.md`.

## cursor

The cursor's per-frame position: the raw interpolated recording, or the rest/move path model's polished route (`cursor/path.rs`), which pins every rest and click and shapes only the glide between them. Key items: `Cursor` struct (owns its event log), `Cursor::new`, `Cursor::at(t_ms) -> FramePoint`, `Cursor::events`.

## render

Reusable per-frame renderer extracted from `exporter.rs`; owns all compositing state except raw decoders and the encoder sink. Key items: `OUT_FPS` constant (60, the preview/test default - export's own output rate comes from `ExportSettings.fps` instead); `RenderMeta` struct (decoder setup info returned by `new`); `FramePose` struct (resolved camera + scene for one frame); `FrameRenderer` struct, `FrameRenderer::new(paths, layout, fps, resolution, preview_cap) -> Result<(Self, RenderMeta)>`, `FrameRenderer::step_camera(t) -> FramePose`, `FrameRenderer::render_at(pose, shot, want) -> Result<Rendered>` (masks each screen layer at its own instant, blends the clip and display-switch dissolves, then composites).

## scene

Defines two-panel scene geometry, resolves `LayoutId` presets into output-pixel rectangles and radii, and provides cross-dissolve interpolation and zoom-driven camera shrink. Key items: `Panel` (rect + radius + alpha), `Scene` (screen + camera panels), `Scene::lerp(a, b, t)`, `shrink_camera(panel, scale, target_scale, min)`, `resolve(id, layout, overlay, sw, sh) -> Scene`.

## preview

Single-frame preview engine: renders one composited frame at an arbitrary scrub position from `edit.json`, reusing `FrameRenderer` so the preview is byte-faithful to the export. Key items: `render_preview(paths, at: PreviewAt, system) -> Result<Vec<u8>>` (fast-forwards step_camera, seek-decodes screen + webcam, composites, PNG-encodes via ffmpeg); `preview_frame(folder, out_ms) -> Result<String, String>` (Tauri command rendering the same frame through the warm cache at the doc's resolved aspect, downscaled to `PREVIEW_LONG_EDGE`, returns a JPEG data URL; it takes OUTPUT ms, where `render_preview` takes a `PreviewAt` and lets its caller pick the clock, output or clip).

## remap

The clip-to-output clock map (`TimeMap`): trim, cuts and speed spans as kept segments with factors and output starts, `out_of`/`clip_of` between the two clocks, and `frame_plan` (the recording frame every output frame shows). The exporter, the one-shot preview and `camera_track` all walk the same plan; `edit::remap_doc` moves every region onto the output clock before the renderer builds its tracks. Mirrored by `src/shared/math/remap.ts`.

## grade

Resolves a document's four stored grade numbers into the eleven parameters of the colour-grade transform, and defines that transform. Pure and stateless; the look is constant for a whole export, so `params_of` runs once in `render_edit::EditState::load`. Key items: `GradeParams` (the eleven parameters), `seed_of(preset)` (the three numbers a pick writes), `params_of(&GradeSettings) -> Option<GradeParams>` (`None` on the identity), `vignette_k(u, v)`, `apply_px(c, p, u, v)` (the reference the WGSL and GLSL transcriptions must match), `gradedraw::draw_grade` (the CPU per-pixel loop).

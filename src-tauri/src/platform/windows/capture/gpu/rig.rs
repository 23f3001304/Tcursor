use super::frames::{Cap, CapFlags, EncoderSpec, FrameTimes};
use super::record::GpuRecorder;
use super::watch::{guard, SendWatch};
use crate::domain::time::Clock;
use crate::process::proc::ffcmd;
use crate::session::record::pause_totals::PauseTotals;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use wgc_windows::core::Interface;
use wgc_windows::Foundation::TimeSpan;
use wgc_windows::Graphics::DirectX::Direct3D11::IDirect3DSurface;
use wgc_windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use wgc_windows::Win32::Graphics::Direct3D11::*;
use wgc_windows::Win32::Graphics::Dxgi::IDXGISurface;
use wgc_windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11SurfaceFromDXGISurface;
use windows_capture::capture::{
    CaptureControl, Context, GraphicsCaptureApiError, GraphicsCaptureApiHandler,
};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::settings::ColorFormat;

#[derive(Default)]
pub struct HandClock(AtomicU64);

impl Clock for HandClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

pub struct Rig {
    pub cap: Cap,
    pub clock: Arc<HandClock>,
    pub totals: Arc<PauseTotals>,
    pub paused: Arc<AtomicBool>,
    pub frame_ts: FrameTimes,
    pub ended: Arc<Mutex<Vec<String>>>,
    pub path: PathBuf,
    pub sizes: Arc<Mutex<Vec<(u64, u32, u32)>>>,
    watch: Arc<SendWatch>,
    stage: Stage,
}

struct Stage {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
}

pub const RED: [u8; 4] = [0, 0, 255, 255];
pub const BLUE: [u8; 4] = [255, 0, 0, 255];

fn device() -> Option<(ID3D11Device, ID3D11DeviceContext)> {
    let (mut device, mut context) = (None, None);
    unsafe {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            Default::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )
        .ok()?;
    }
    Some((device?, context?))
}

impl Rig {
    pub fn new(name: &str) -> Option<Self> {
        let path = std::env::temp_dir().join(format!("tcursor-cap-{name}.mp4"));
        let _ = std::fs::remove_file(&path);
        Self::at(path)
    }

    pub fn at(path: PathBuf) -> Option<Self> {
        Self::watched(path, SendWatch::default())
    }

    pub fn watched(path: PathBuf, watch: SendWatch) -> Option<Self> {
        let Some((device, context)) = device() else {
            eprintln!("no D3D11 device here, skipping");
            return None;
        };
        let clock = Arc::new(HandClock::default());
        let totals = Arc::new(PauseTotals::new());
        let paused = Arc::new(AtomicBool::new(false));
        let frame_ts = FrameTimes::default();
        let ended = Arc::new(Mutex::new(Vec::new()));
        let log = ended.clone();
        let sizes = Arc::new(Mutex::new(Vec::new()));
        let told = sizes.clone();
        let watch = Arc::new(watch);
        let cap = Cap::new(Context {
            flags: CapFlags {
                enc: EncoderSpec {
                    fps: 60,
                    path: path.to_string_lossy().into_owned(),
                },
                clock: clock.clone(),
                frame_ts: frame_ts.clone(),
                paused: paused.clone(),
                totals: totals.clone(),
                ended: Arc::new(move |why: &str| log.lock().unwrap().push(why.to_string())),
                watch: watch.clone(),
                seed: None,
                on_size: Some(Box::new(move |at, w, h| {
                    told.lock().unwrap().push((at, w, h))
                })),
            },
            device: device.clone(),
            device_context: context.clone(),
        })
        .ok()?;
        Some(Self {
            cap,
            clock,
            totals,
            paused,
            frame_ts,
            ended,
            path,
            sizes,
            watch,
            stage: Stage { device, context },
        })
    }

    pub fn at_ms(&self, ms: u64) {
        self.clock.0.store(ms, Ordering::SeqCst);
    }

    pub fn show(&mut self, ms: u64, dims: (u32, u32), bgra: [u8; 4]) -> anyhow::Result<()> {
        self.show_pixels(ms, dims, &bgra.repeat((dims.0 * dims.1) as usize))
    }

    pub fn show_pixels(&mut self, ms: u64, dims: (u32, u32), bgra: &[u8]) -> anyhow::Result<()> {
        self.at_ms(ms);
        self.stage.show(&mut self.cap, dims, bgra)
    }

    pub fn recorder(self) -> GpuRecorder {
        let thread = std::thread::spawn(|| Ok(()));
        GpuRecorder {
            control: CaptureControl::new(
                thread,
                Arc::new(AtomicBool::new(false)),
                Arc::new(self.cap.into()),
            ),
            frame_ts: self.frame_ts,
            watch: self.watch,
            path: self.path.to_string_lossy().into_owned(),
        }
    }

    pub fn streaming(self, dims: (u32, u32)) -> GpuRecorder {
        let Self {
            cap,
            clock,
            frame_ts,
            path,
            watch,
            stage,
            ended,
            ..
        } = self;
        guard(
            &watch,
            Arc::new(move |why: &str| ended.lock().unwrap().push(why.to_string())),
        );
        let halt = Arc::new(AtomicBool::new(false));
        let idle = std::thread::spawn(|| Ok::<(), GraphicsCaptureApiError<anyhow::Error>>(()));
        let cap = CaptureControl::new(idle, halt.clone(), Arc::new(cap.into())).callback();
        let (live, stop) = (Arc::clone(&cap), halt.clone());
        let thread = std::thread::spawn(move || {
            let mut seed = 7u32;
            let mut pixels = vec![0u8; (dims.0 * dims.1 * 4) as usize];
            while !stop.load(Ordering::SeqCst) {
                for px in pixels.chunks_exact_mut(4) {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    px.copy_from_slice(&seed.to_le_bytes());
                }
                clock.0.fetch_add(17, Ordering::SeqCst);
                let _ = stage.show(&mut *live.lock(), dims, &pixels);
            }
            Ok(())
        });
        GpuRecorder {
            control: CaptureControl::new(thread, halt, cap),
            frame_ts,
            watch,
            path: path.to_string_lossy().into_owned(),
        }
    }
}

impl Stage {
    fn show(&self, cap: &mut Cap, dims: (u32, u32), pixels: &[u8]) -> anyhow::Result<()> {
        let tex = super::fit::texture(&self.device, dims)?;
        unsafe {
            self.context
                .UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), dims.0 * 4, 0)
        };
        let dxgi: IDXGISurface = tex.cast()?;
        let surface: IDirect3DSurface =
            unsafe { CreateDirect3D11SurfaceFromDXGISurface(&dxgi)? }.cast()?;
        let mut scratch = Vec::new();
        let mut frame = Frame::new(
            &self.device,
            surface,
            tex,
            TimeSpan::default(),
            &self.context,
            &mut scratch,
            dims.0,
            dims.1,
            ColorFormat::Bgra8,
            None,
        );
        cap.on_frame_arrived(
            &mut frame,
            InternalCaptureControl::new(Arc::new(AtomicBool::new(false))),
        )
    }
}

fn decoded(video: &Path, filter: &str) -> Vec<u8> {
    ffcmd("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(video)
        .args(["-vf", filter])
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .expect("ffmpeg")
        .stdout
}

pub fn first_row(video: &Path, y: u32) -> Vec<u8> {
    decoded(video, &format!("crop=iw:2:0:{y}"))
}

pub fn pixels(video: &Path) -> Vec<[u8; 3]> {
    decoded(video, "scale=1:1")
        .chunks_exact(3)
        .map(|p| [p[0], p[1], p[2]])
        .collect()
}

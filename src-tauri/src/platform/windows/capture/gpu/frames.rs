use super::encoder::Encoder;
use super::fit::FrameFit;
use super::hold::Held;
use super::pool::{Picture, Pool};
use super::restart::EncoderSeed;
use super::size::SizeWatch;
use super::watch::SendWatch;
use crate::domain::time::Clock;
use crate::ports::capture::OnSize;
use crate::session::record::pause_clock::{FrameTick, PauseClock};
use crate::session::record::pause_totals::PauseTotals;
use crate::session::record::{Notify, CAPTURE_CLOSED};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use wgc_windows::core::Interface;
use wgc_windows::Win32::Graphics::Direct3D11::ID3D11Multithread;
use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;

pub use crate::session::record::video_sink::FrameTimes;

#[derive(Clone)]
pub struct EncoderSpec {
    pub fps: u32,
    pub path: String,
}

pub struct CapFlags {
    pub enc: EncoderSpec,
    pub clock: Arc<dyn Clock>,
    pub frame_ts: FrameTimes,
    pub paused: Arc<AtomicBool>,
    pub totals: Arc<PauseTotals>,
    pub ended: Notify,
    pub watch: Arc<SendWatch>,
    pub(super) seed: Option<EncoderSeed>,
    pub(super) on_size: Option<OnSize>,
}

pub struct Cap {
    pub encoder: Option<Encoder>,
    pub(super) clock: Arc<dyn Clock>,
    frame_ts: FrameTimes,
    pub(super) paused: Arc<AtomicBool>,
    pub(super) pause_clock: PauseClock,
    pub(super) totals: Arc<PauseTotals>,
    pub(super) ended: Notify,
    pub(super) watch: Arc<SendWatch>,
    pub(super) handed_over: bool,
    pub(super) done: bool,
    pub(super) failure: Option<String>,
    pub(super) held: Option<Held>,
    pub(super) gfx: Context<()>,
    pool: Option<Pool>,
    pub(super) enc: EncoderSpec,
    pub(super) enc_dims: (u32, u32),
    fit: FrameFit,
    sizes: SizeWatch,
    on_size: Option<OnSize>,
}

fn record_if_encoded(
    frame_ts: &FrameTimes,
    sync_ms: u64,
    encoded: anyhow::Result<()>,
) -> anyhow::Result<()> {
    if let Err(e) = &encoded {
        eprintln!("[capture] encoder rejected a frame at {sync_ms} ms: {e:#}");
    }
    encoded?;
    frame_ts
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(sync_ms);
    Ok(())
}

impl GraphicsCaptureApiHandler for Cap {
    type Flags = CapFlags;
    type Error = anyhow::Error;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        let Context {
            flags,
            device,
            device_context,
        } = ctx;
        // INVARIANT: the encoder reads our pictures through this device from its own thread, and
        // Direct3D crashes or hands it black ones unless the device is told to expect that.
        let _ = unsafe {
            device
                .cast::<ID3D11Multithread>()?
                .SetMultithreadProtected(true)
        };
        let (encoder, enc_dims, pause_clock) = match flags.seed {
            Some(s) => (Some(s.encoder), s.dims, s.pause_clock),
            None => (None, (0, 0), PauseClock::new(flags.totals.clone())),
        };
        Ok(Self {
            encoder,
            enc: flags.enc,
            enc_dims,
            clock: flags.clock,
            frame_ts: flags.frame_ts,
            paused: flags.paused,
            pause_clock,
            totals: flags.totals,
            ended: flags.ended,
            watch: flags.watch,
            handed_over: false,
            done: false,
            failure: None,
            held: None,
            gfx: Context {
                flags: (),
                device,
                device_context,
            },
            pool: None,
            fit: FrameFit::new(),
            sizes: SizeWatch::default(),
            on_size: flags.on_size,
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        _ctl: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        if self.done {
            return Ok(());
        }
        let sent = self.encode(frame);
        if let Err(e) = &sent {
            self.fail(e);
        }
        sent
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        if self.handed_over {
            return Ok(());
        }
        let failure = self.close();
        (self.ended)(CAPTURE_CLOSED);
        failure.map_or(Ok(()), |e| Err(anyhow::anyhow!(e)))
    }
}

impl Cap {
    fn encode(&mut self, frame: &mut Frame) -> anyhow::Result<()> {
        let size = (frame.width(), frame.height());
        if self.enc_dims == (0, 0) {
            self.enc_dims = ((size.0 & !1).max(2), (size.1 & !1).max(2));
        }
        let now = self.clock.now_ms();
        let paused = self.paused.load(Ordering::SeqCst);
        let Some(tick) = self.pause_clock.tick(now, paused) else {
            return Ok(());
        };
        self.sizes.saw(size, tick.sync_ms);
        let dims = self.enc_dims;
        let device = &self.gfx.device;
        let pool = self.pool.get_or_insert_with(|| Pool::new(device, dims));
        let picture = pool.take()?;
        if !self.fit.draw(&self.gfx, frame, dims, picture.canvas()) {
            eprintln!("[capture] no fit for a {size:?} frame into {dims:?}");
            return Ok(());
        }
        self.send(Arc::new(picture), tick)
    }

    pub(super) fn send(&mut self, picture: Arc<Picture>, tick: FrameTick) -> anyhow::Result<()> {
        let sent = match &mut self.encoder {
            Some(e) => {
                let _sending = self.watch.sending();
                e.send(picture.clone(), tick.pts_100ns)
            }
            None => Encoder::open(&self.enc, self.enc_dims, &picture, &self.watch)
                .map(|e| self.encoder = Some(e)),
        };
        let sent_ms = tick.sync_ms;
        self.held = Some(Held { picture, sent_ms });
        if let Some((at, (w, h))) = self.sizes.settled(sent_ms) {
            if let Some(tell) = &mut self.on_size {
                tell(at, w, h);
            }
        }
        record_if_encoded(&self.frame_ts, sent_ms, sent)
    }
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;

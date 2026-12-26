use super::encoder::Encoder;
use super::frames::{Cap, CapFlags, EncoderSpec};
use super::record::{start_capture, GpuRecorder, GpuStart};
use crate::session::record::pause_clock::PauseClock;

pub struct EncoderSeed {
    pub encoder: Encoder,
    pub dims: (u32, u32),
    pub pause_clock: PauseClock,
}

impl Cap {
    pub(super) fn take_seed(&mut self) -> (EncoderSpec, Option<EncoderSeed>) {
        self.handed_over = true;
        self.done = true;
        let (spec, dims) = (self.enc.clone(), self.enc_dims);
        let pause_clock =
            std::mem::replace(&mut self.pause_clock, PauseClock::new(self.totals.clone()));
        (
            spec,
            self.encoder.take().map(|encoder| EncoderSeed {
                encoder,
                dims,
                pause_clock,
            }),
        )
    }
}

impl GpuRecorder {
    pub fn restart(self, mut cfg: GpuStart, target_id: Option<&str>) -> anyhow::Result<Self> {
        let Self {
            control,
            frame_ts,
            watch,
            path,
        } = self;
        let cap = control.callback();
        let (enc, seed) = cap.lock().take_seed();
        if let Err(e) = control.stop() {
            if let Some(s) = seed {
                let _ = s.encoder.finish();
            }
            anyhow::bail!("gpu capture stop: {e:?}");
        }
        let flags = CapFlags {
            enc,
            clock: cfg.clock.clone(),
            frame_ts: frame_ts.clone(),
            paused: cfg.paused.clone(),
            totals: cfg.totals.clone(),
            ended: cfg.ended.clone(),
            watch: watch.clone(),
            seed,
            on_size: cfg.on_size.take(),
        };
        let control = start_capture(&cfg, target_id, flags)?;
        Ok(Self {
            control,
            frame_ts,
            watch,
            path,
        })
    }
}

use crate::audio::level::{block_rms_f32, block_rms_i16, LevelSlot};
use crate::audio::track::{latency_ms, Alarm, Track, TrackClock};
use crate::session::record::Notify;
use cpal::traits::{DeviceTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub struct SystemAudioHandle {
    stream: cpal::Stream,
    writer: Arc<Mutex<Option<Track>>>,
    alarm: Arc<Alarm>,
}

impl SystemAudioHandle {
    pub fn keep_up(&self) {
        let mut w = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(Err(e)) = w.as_mut().map(Track::keep_up) {
            self.alarm.raise(&e);
        }
    }

    pub fn stop(self) -> std::io::Result<()> {
        drop(self.stream);
        if let Some(w) = self.writer.lock().unwrap_or_else(|e| e.into_inner()).take() {
            w.finalize()?;
        }
        Ok(())
    }
}

pub struct SystemAudio;

impl SystemAudio {
    pub fn loopback(
        loopback: Option<(cpal::Device, cpal::SupportedStreamConfig)>,
        wav_path: &str,
        paused: Arc<AtomicBool>,
        time: TrackClock,
        level: Option<Arc<LevelSlot>>,
        warn: Notify,
    ) -> anyhow::Result<SystemAudioHandle> {
        let (device, config) =
            loopback.ok_or_else(|| anyhow::anyhow!("no default output device"))?;
        let sample_rate = config.sample_rate().0;
        let channels = config.channels();
        let writer = Arc::new(Mutex::new(Some(Track::create(
            wav_path,
            sample_rate,
            channels,
            time,
        )?)));
        let alarm = Alarm::new("system", warn);
        let full = alarm.clone();
        let w2 = writer.clone();
        let lv = level.clone();
        let lost = alarm.clone();
        let err_fn = move |e: cpal::StreamError| lost.raise(&e);
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_input_stream(
                &config.into(),
                move |data: &[f32], info: &cpal::InputCallbackInfo| {
                    if paused.load(Ordering::SeqCst) {
                        return;
                    }
                    if let Some(l) = lv.as_ref() {
                        l.push(block_rms_f32(data));
                    }
                    let s: Vec<i16> = data
                        .iter()
                        .map(|&x| (x.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                        .collect();
                    let mut w = w2.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(Err(e)) = w.as_mut().map(|w| w.write(latency_ms(info), &s)) {
                        full.raise(&e);
                    }
                },
                err_fn,
                None,
            )?,
            cpal::SampleFormat::I16 => device.build_input_stream(
                &config.into(),
                move |data: &[i16], info: &cpal::InputCallbackInfo| {
                    if paused.load(Ordering::SeqCst) {
                        return;
                    }
                    if let Some(l) = level.as_ref() {
                        l.push(block_rms_i16(data));
                    }
                    let mut w = w2.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(Err(e)) = w.as_mut().map(|w| w.write(latency_ms(info), data)) {
                        full.raise(&e);
                    }
                },
                err_fn,
                None,
            )?,
            other => anyhow::bail!("unsupported sample format: {other:?}"),
        };
        stream.play()?;
        Ok(SystemAudioHandle {
            stream,
            writer,
            alarm,
        })
    }
}

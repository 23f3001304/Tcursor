use super::frames::EncoderSpec;
use super::output::{create, profile, Kind, KINDS};
use super::pool::Picture;
use super::watch::{SendWatch, ENCODER_STUCK};
use anyhow::{anyhow, bail};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;
use wgc_windows::core::{Ref, Result as WinResult};
use wgc_windows::Foundation::{TimeSpan, TypedEventHandler};
use wgc_windows::Media::Core::{
    MediaStreamSample, MediaStreamSource, MediaStreamSourceSampleRequest,
    MediaStreamSourceSampleRequestedEventArgs, MediaStreamSourceStartingEventArgs,
    VideoStreamDescriptor,
};
use wgc_windows::Media::MediaProperties::{MediaEncodingSubtypes, VideoEncodingProperties};
use wgc_windows::Media::Transcoding::{MediaTranscoder, PrepareTranscodeResult};

const FIRST_ANSWER: Duration = Duration::from_secs(6);
const ANSWER: Duration = Duration::from_secs(30);

type Sent = Option<(Arc<Picture>, i64)>;

#[derive(Default)]
struct Progress {
    taken: u64,
    ended: Option<String>,
}

#[derive(Default)]
struct Desk {
    progress: Mutex<Progress>,
    news: Condvar,
}

impl Desk {
    fn open(&self) -> MutexGuard<'_, Progress> {
        self.progress.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn tell(&self, change: impl FnOnce(&mut Progress)) {
        change(&mut self.open());
        self.news.notify_all();
    }
}

pub struct Encoder {
    pictures: Sender<Sent>,
    desk: Arc<Desk>,
    worker: Option<JoinHandle<Result<(), String>>>,
    sent: u64,
}

fn give(request: &MediaStreamSourceSampleRequest, picture: Arc<Picture>, at: i64) -> WinResult<()> {
    let at = TimeSpan { Duration: at };
    let sample = MediaStreamSample::CreateFromDirect3D11Surface(&picture.surface(), at)?;
    let reading = Mutex::new(Some(picture));
    sample.Processed(&TypedEventHandler::new(move |_, _| {
        reading.lock().unwrap_or_else(|e| e.into_inner()).take();
        Ok(())
    }))?;
    request.SetSample(&sample)
}

fn source(
    dims: (u32, u32),
    pictures: Receiver<Sent>,
    desk: Arc<Desk>,
) -> WinResult<MediaStreamSource> {
    let raw = MediaEncodingSubtypes::Bgra8()?;
    let raw = VideoEncodingProperties::CreateUncompressed(&raw, dims.0, dims.1)?;
    let source = MediaStreamSource::CreateFromDescriptor(&VideoStreamDescriptor::Create(&raw)?)?;
    source.SetBufferTime(TimeSpan::default())?;
    source.Starting(&TypedEventHandler::new(
        |_, args: Ref<'_, MediaStreamSourceStartingEventArgs>| {
            let request = args.ok()?.Request()?;
            request.SetActualStartPosition(TimeSpan::default())
        },
    ))?;
    let over = AtomicBool::new(false);
    source.SampleRequested(&TypedEventHandler::new(
        move |_, args: Ref<'_, MediaStreamSourceSampleRequestedEventArgs>| {
            let request = args.ok()?.Request()?;
            let next = match over.load(Ordering::SeqCst) {
                true => None,
                false => pictures.recv().ok().flatten(),
            };
            let Some((picture, at)) = next else {
                over.store(true, Ordering::SeqCst);
                return request.SetSample(None);
            };
            let given = give(&request, picture, at);
            desk.tell(|p| match &given {
                Ok(()) => p.taken += 1,
                Err(e) => p.ended = Some(e.to_string()),
            });
            given
        },
    ))?;
    Ok(source)
}

fn prepare(
    kind: Kind,
    spec: &EncoderSpec,
    dims: (u32, u32),
    source: &MediaStreamSource,
) -> anyhow::Result<PrepareTranscodeResult> {
    let out = create(&spec.path)?;
    let transcoder = MediaTranscoder::new()?;
    transcoder.SetHardwareAccelerationEnabled(kind.hardware)?;
    let profile = profile(kind, spec, dims)?;
    let ready = transcoder
        .PrepareMediaStreamSourceTranscodeAsync(source, &out, &profile)?
        .get()?;
    if !ready.CanTranscode()? {
        bail!("{kind:?} cannot be used: {:?}", ready.FailureReason()?);
    }
    Ok(ready)
}

impl Encoder {
    pub fn open(
        spec: &EncoderSpec,
        dims: (u32, u32),
        first: &Arc<Picture>,
        watch: &SendWatch,
    ) -> anyhow::Result<Self> {
        let mut why = None;
        for kind in KINDS {
            // INVARIANT: opening and the first picture count as two sends, and `FIRST_ANSWER` is
            // shorter than the time a send may take, so a slow start is not taken for a stuck one.
            let opening = watch.sending();
            let started = Self::start(kind, spec, dims);
            drop(opening);
            let opened = started.and_then(|mut e| {
                let _sending = watch.sending();
                e.hand_over(first.clone(), 0, FIRST_ANSWER)?;
                Ok(e)
            });
            match opened {
                Ok(e) => return Ok(e),
                Err(e) => {
                    eprintln!("[capture] {kind:?} did not start at {dims:?}: {e:#}");
                    why.get_or_insert(e);
                }
            }
        }
        Err(why.unwrap_or_else(|| anyhow!("no video encoder")))
    }

    pub fn start(kind: Kind, spec: &EncoderSpec, dims: (u32, u32)) -> anyhow::Result<Self> {
        let (pictures, asked) = channel();
        let desk = Arc::new(Desk::default());
        let source = source(dims, asked, desk.clone())?;
        let ready = prepare(kind, spec, dims, &source)?;
        let end = desk.clone();
        let worker = std::thread::Builder::new()
            .name("video-encoder".into())
            .spawn(move || {
                let done = ready.TranscodeAsync().and_then(|t| t.get());
                drop((ready, source));
                let done = done.map_err(|e| e.to_string());
                let why = done.clone().err();
                end.tell(|p| p.ended = Some(why.unwrap_or("it stopped early".into())));
                done
            })?;
        Ok(Self {
            pictures,
            desk,
            worker: Some(worker),
            sent: 0,
        })
    }

    pub fn send(&mut self, picture: Arc<Picture>, pts_100ns: i64) -> anyhow::Result<()> {
        self.hand_over(picture, pts_100ns, ANSWER)
    }

    fn hand_over(&mut self, picture: Arc<Picture>, at: i64, wait: Duration) -> anyhow::Result<()> {
        self.sent += 1;
        let _ = self.pictures.send(Some((picture, at)));
        let open = |p: &mut Progress| p.taken < self.sent && p.ended.is_none();
        let (progress, _) = self
            .desk
            .news
            .wait_timeout_while(self.desk.open(), wait, open)
            .unwrap_or_else(|e| e.into_inner());
        match &progress.ended {
            Some(why) => bail!("the video encoder stopped: {why}"),
            None if progress.taken < self.sent => bail!(ENCODER_STUCK),
            None => Ok(()),
        }
    }

    pub fn finish(mut self) -> Result<(), String> {
        let _ = self.pictures.send(None);
        let worker = self.worker.take().map(JoinHandle::join);
        worker.map_or(Ok(()), |w| {
            w.unwrap_or(Err("the video encoder crashed".into()))
        })
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        let Some(worker) = self.worker.take() else {
            return;
        };
        let _ = self.pictures.send(None);
        let open = |p: &mut Progress| p.taken > 0 && p.ended.is_none();
        let waited = self
            .desk
            .news
            .wait_timeout_while(self.desk.open(), ANSWER, open);
        let ended = waited.unwrap_or_else(|e| e.into_inner()).0.ended.is_some();
        if ended {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
#[path = "encoder_tests.rs"]
mod tests;

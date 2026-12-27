use std::sync::{Arc, Mutex, MutexGuard};

use tauri::async_runtime::{channel, spawn_blocking, Mutex as Turn, Receiver};
use tauri::ipc::Response;
use tauri::Manager;

use crate::platform::Platform;
use crate::ports::capture::{CapturePort, OnPicture, TargetId, TargetPicture};

// The newest picture of a target. One that nobody fetched in time makes room for the next.
struct Newest {
    picture: Arc<Mutex<Option<TargetPicture>>>,
    news: Turn<Receiver<()>>,
}

impl Newest {
    fn new() -> (Self, OnPicture) {
        let (tell, news) = channel(1);
        let picture = Arc::new(Mutex::new(None));
        let (to, mut tell) = (picture.clone(), Some(tell));
        let show = move |p: Option<TargetPicture>| {
            if p.is_none() {
                tell = None;
            }
            if let Some(tell) = &tell {
                *to.lock().unwrap_or_else(|e| e.into_inner()) = p;
                let _ = tell.try_send(());
            }
        };
        let news = Turn::new(news);
        (Self { picture, news }, Box::new(show))
    }

    // Waits for a picture that was not fetched before. None once there are no more.
    async fn next(&self) -> Option<TargetPicture> {
        let mut news = self.news.lock().await;
        while news.recv().await.is_some() {
            let picture = self
                .picture
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take();
            if picture.is_some() {
                return picture;
            }
        }
        None
    }
}

struct Look {
    newest: Arc<Newest>,
    _live: Box<dyn Send>,
}

#[derive(Default)]
struct Now {
    id: u64,
    look: Option<Look>,
}

// The live picture of what is going to be recorded. There is one at a time, and the highest number wins,
// because commands may overtake each other.
#[derive(Default)]
pub struct LookSession(Mutex<Now>);

impl LookSession {
    fn now(&self) -> MutexGuard<'_, Now> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    // Takes away look `id` or the one before it, and lets in only number `from` and up.
    // INVARIANT: what comes out is dropped without the lock, because that waits for the capture to end.
    fn clear(&self, id: u64, from: u64) -> Result<Option<Look>, String> {
        let mut now = self.now();
        if now.id > id {
            return Err("something else is being looked at".into());
        }
        now.id = from;
        Ok(now.look.take())
    }

    fn open(
        &self,
        id: u64,
        capture: &dyn CapturePort,
        target: &TargetId,
        max_w: u32,
    ) -> Result<(), String> {
        drop(self.clear(id, id)?);
        let (newest, show) = Newest::new();
        let newest = Arc::new(newest);
        let look = Look {
            newest,
            _live: capture.live(target, max_w, show)?,
        };
        let mut now = self.now();
        if now.id != id {
            drop(now);
            drop(look);
            return Err("something else is being looked at".into());
        }
        now.look = Some(look);
        Ok(())
    }

    fn close(&self, id: u64) {
        drop(self.clear(id, id + 1));
    }

    fn newest(&self, id: u64) -> Option<Arc<Newest>> {
        let now = self.now();
        let look = now.look.as_ref().filter(|_| now.id == id);
        look.map(|l| l.newest.clone())
    }
}

#[tauri::command]
pub async fn look_open(
    id: u64,
    target: String,
    max_w: u32,
    app: tauri::AppHandle,
) -> Result<(), String> {
    let open = move || {
        let platform = app.state::<Arc<Platform>>();
        let target = TargetId::from_arg(Some(&target));
        let session = app.state::<LookSession>();
        session.open(id, platform.capture.as_ref(), &target, max_w)
    };
    spawn_blocking(open).await.map_err(|e| e.to_string())?
}

// The next picture as a JPEG, as soon as something changed. Empty once there are no more.
#[tauri::command]
pub async fn look_next(id: u64, app: tauri::AppHandle) -> Result<Response, String> {
    let newest = app.state::<LookSession>().newest(id);
    let picture = match newest {
        Some(n) => n.next().await,
        None => None,
    };
    let Some(picture) = picture else {
        return Ok(Response::new(Vec::new()));
    };
    let jpeg = spawn_blocking(move || crate::commands::jpeg(&picture)).await;
    let jpeg = jpeg.map_err(|e| e.to_string())?;
    Ok(Response::new(jpeg.ok_or("no picture could be made")?))
}

#[tauri::command]
pub async fn look_stop(id: u64, app: tauri::AppHandle) -> Result<(), String> {
    let stop = move || app.state::<LookSession>().close(id);
    spawn_blocking(stop).await.map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;

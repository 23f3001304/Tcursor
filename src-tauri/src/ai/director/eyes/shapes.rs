use crate::edit::object::Object;
use crate::objects::desk::{Desk, State};
use crate::objects::job::Bench;
use crate::session::paths::ProjectPaths;
use std::sync::Arc;
use std::time::{Duration, Instant};

// Longer than this nobody waits for a picture. A client that asks over a pipe gives up after a minute.
const PATIENCE: Duration = Duration::from_secs(40);
const EVERY: Duration = Duration::from_millis(60);

// The shapes of a draft's objects, found while the AI goes on with its work.
#[derive(Default)]
pub struct Shapes {
    desk: Arc<Desk>,
    last: State,
}

impl Drop for Shapes {
    fn drop(&mut self) {
        self.desk.stop();
    }
}

impl Shapes {
    pub fn want(&mut self, b: Bench, paths: &ProjectPaths, all: &[Object]) {
        let folder = paths.folder.clone();
        let tell = Arc::new(|_: State| {});
        self.last = self.desk.want(b, folder, all.to_vec(), None, tell);
    }

    pub fn wait(&mut self) {
        let began = Instant::now();
        loop {
            let busy = self.desk.busy();
            self.last = self.desk.state();
            if !busy || began.elapsed() > PATIENCE {
                return;
            }
            std::thread::sleep(EVERY);
        }
    }

    pub fn missed(&self) -> Vec<String> {
        let trouble = self.last.trouble.iter();
        let mut out: Vec<String> = trouble
            .map(|(id, why)| format!("{id} was not found, so what is for it does not show: {why}"))
            .collect();
        if let Some(busy) = &self.last.now {
            let part = (busy.now.part * 100.0) as u32;
            out.push(format!(
                "{} is still being followed through the recording ({part} %), so what is for it does not show yet. Look again later.",
                busy.id
            ));
        }
        out
    }
}

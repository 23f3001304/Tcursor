use std::sync::{Arc, Mutex};

pub type FrameTimes = Arc<Mutex<Vec<u64>>>;

pub fn copied(times: &FrameTimes) -> Vec<u64> {
    times.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

pub struct VideoStopped {
    pub frames: u64,
    pub frame_ts: Vec<u64>,
    pub error: Option<String>,
}

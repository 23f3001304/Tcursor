use std::path::PathBuf;
use std::sync::Mutex;

fn recents_path() -> PathBuf {
    dirs_next::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("TCursor")
        .join("recents.json")
}

// INVARIANT: the stop path touches the real recents list, so a test that stops a take holds
// this guard, which lets one such test run at a time and puts the list back byte for byte.
pub struct RecentsGuard(
    Option<Vec<u8>>,
    #[allow(dead_code)] std::sync::MutexGuard<'static, ()>,
);

impl RecentsGuard {
    pub fn hold() -> Self {
        static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
        let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        Self(std::fs::read(recents_path()).ok(), turn)
    }
}

impl Drop for RecentsGuard {
    fn drop(&mut self) {
        let _ = match self.0.take() {
            Some(b) => std::fs::write(recents_path(), b),
            None => std::fs::remove_file(recents_path()),
        };
    }
}

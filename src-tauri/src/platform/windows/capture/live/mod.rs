mod board;
mod gpu;
mod shrink;
mod stills;

use super::target;
use crate::ports::capture::{OnPicture, TargetId, TargetPicture};

// Passes a picture on only if it is not the one before. The card with the picture is itself on the
// screen: drawing the same picture again would make the screen change, and that would never end.
struct Changes {
    show: OnPicture,
    last: Option<TargetPicture>,
}

impl Changes {
    fn new(show: OnPicture) -> Self {
        Self { show, last: None }
    }

    fn put(&mut self, picture: Option<TargetPicture>) {
        if picture.is_some() && picture != self.last {
            (self.show)(picture.clone());
            self.last = picture;
        }
    }

    fn over(&mut self) {
        (self.show)(None);
    }
}

pub(super) fn start(
    target: &TargetId,
    max_w: u32,
    show: OnPicture,
) -> Result<Box<dyn Send>, String> {
    if !target::exists(target.as_arg().as_deref()) {
        return Err("That window or display is no longer there".into());
    }
    let max_w = max_w.clamp(16, 1920);
    match gpu::Look::open(target, max_w) {
        Ok(look) => Ok(Box::new(look.shown_to(Changes::new(show)))),
        // Windows 10 cannot hide the yellow line around what is captured, and some machines have
        // no graphics card to capture with.
        Err(e) => {
            eprintln!("[live] no live capture ({e:#}), taking stills");
            Ok(Box::new(stills::start(*target, max_w, Changes::new(show))))
        }
    }
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;

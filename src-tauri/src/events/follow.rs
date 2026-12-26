use crate::events::model::ScreenInfo;
use crate::events::remap::Remap;
use crate::ports::capture::{CaptureGeometry, TargetId};

const STILL_MS: u64 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub target: TargetId,
    pub at: CaptureGeometry,
    pub canvas: ScreenInfo,
    pub scaled: bool,
}

impl Source {
    fn remap(&self) -> Option<Remap> {
        let (at, to) = (&self.at, &self.canvas);
        let (from, canvas) = ((at.origin_x, at.origin_y), (to.origin_x, to.origin_y));
        if !self.scaled {
            return (from != canvas).then(|| Remap::shifted(from, canvas));
        }
        let same = from == canvas && (at.w, at.h) == (to.w, to.h);
        (!same).then(|| Remap::for_switch(from, (at.w, at.h), canvas, (to.w, to.h)))
    }
}

pub struct Follow {
    source: Source,
    remap: Option<Remap>,
    moved_ms: Option<u64>,
}

impl Follow {
    pub fn new(source: Source) -> Self {
        Self {
            remap: source.remap(),
            source,
            moved_ms: None,
        }
    }

    pub fn target(&self) -> TargetId {
        self.source.target
    }

    pub fn seen(&mut self, now_ms: u64, at: CaptureGeometry) {
        if at != self.source.at {
            self.source.at = at;
            self.remap = self.source.remap();
            self.moved_ms = Some(now_ms);
        }
    }

    pub fn moving(&self, now_ms: u64) -> bool {
        self.moved_ms.is_some_and(|m| now_ms < m + STILL_MS)
    }

    pub fn place(&self, x: i32, y: i32) -> (i32, i32) {
        self.remap.map_or((x, y), |r| r.apply(x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(origin_x: i32, origin_y: i32, w: u32, h: u32) -> CaptureGeometry {
        CaptureGeometry {
            w,
            h,
            origin_x,
            origin_y,
        }
    }

    fn window(scaled: bool) -> Follow {
        Follow::new(Source {
            target: TargetId::Window(7),
            at: at(100, 50, 800, 600),
            canvas: ScreenInfo {
                w: 800,
                h: 600,
                origin_x: 100,
                origin_y: 50,
            },
            scaled,
        })
    }

    #[test]
    fn a_window_that_stays_put_keeps_every_position() {
        let mut f = window(true);
        f.seen(10, at(100, 50, 800, 600));
        assert!(!f.moving(10));
        assert_eq!(f.place(321, 123), (321, 123));
        assert_eq!(f.place(5, 5), (5, 5), "outside the window stays outside");
    }

    #[test]
    fn a_moved_window_keeps_the_pointer_on_the_same_spot_of_the_picture() {
        for scaled in [true, false] {
            let mut f = window(scaled);
            f.seen(10, at(500, 250, 800, 600));
            assert_eq!(f.place(500, 250), (100, 50));
            assert_eq!(f.place(500 + 400, 250 + 300), (100 + 400, 50 + 300));
        }
    }

    #[test]
    fn a_resized_window_is_fitted_the_way_its_picture_is() {
        let mut f = window(true);
        f.seen(10, at(100, 50, 1600, 600));
        assert_eq!(f.place(100, 50), (100, 50 + 150));
        assert_eq!(f.place(100 + 800, 50 + 300), (100 + 400, 50 + 300));
    }

    #[test]
    fn the_compatibility_recorder_crops_a_resized_window_and_so_does_the_pointer() {
        let mut f = window(false);
        f.seen(10, at(100, 50, 1600, 600));
        assert_eq!(f.place(100 + 700, 50 + 300), (100 + 700, 50 + 300));
    }

    #[test]
    fn a_window_counts_as_moving_until_it_has_been_still_a_moment() {
        let mut f = window(true);
        assert!(!f.moving(0));
        f.seen(1000, at(110, 50, 800, 600));
        f.seen(1016, at(110, 50, 800, 600));
        assert!(f.moving(1099));
        assert!(!f.moving(1100));
    }
}

use crate::session::record::frame_fit::{letterbox, only_trims};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remap {
    from_origin: (i32, i32),
    from_size: (u32, u32),
    canvas_origin: (i32, i32),
    fit: (i32, i32, i32, i32),
}

impl Remap {
    pub fn for_switch(
        new_origin: (i32, i32),
        new_size: (u32, u32),
        canvas_origin: (i32, i32),
        canvas_size: (u32, u32),
    ) -> Self {
        let from = if only_trims(new_size, canvas_size) {
            canvas_size
        } else {
            new_size
        };
        Self {
            from_origin: new_origin,
            from_size: (from.0.max(1), from.1.max(1)),
            canvas_origin,
            fit: letterbox(new_size, canvas_size),
        }
    }

    pub fn shifted(new_origin: (i32, i32), canvas_origin: (i32, i32)) -> Self {
        Self {
            from_origin: new_origin,
            from_size: (1, 1),
            canvas_origin,
            fit: (0, 0, 1, 1),
        }
    }

    pub fn apply(&self, x: i32, y: i32) -> (i32, i32) {
        let (l, t, r, b) = self.fit;
        let (from, size, to) = (self.from_origin, self.from_size, self.canvas_origin);
        (
            axis(x, from.0, size.0, (l, r - l), to.0),
            axis(y, from.1, size.1, (t, b - t), to.1),
        )
    }
}

fn axis(v: i32, origin: i32, size: u32, fit: (i32, i32), canvas_origin: i32) -> i32 {
    let (fit_start, fit_len) = fit;
    let local = i64::from(v) - i64::from(origin);
    let mapped = (local * i64::from(fit_len)).div_euclid(i64::from(size.max(1)))
        + i64::from(fit_start)
        + i64::from(canvas_origin);
    mapped.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_same_size_display_is_the_identity_plus_the_origin_shift() {
        let r = Remap::for_switch((1920, 0), (1920, 1080), (0, 0), (1920, 1080));
        assert_eq!(r.apply(1920, 0), (0, 0));
        assert_eq!(r.apply(1920 + 300, 200), (300, 200));
        assert_eq!(r.apply(1920 + 1919, 1079), (1919, 1079));
    }

    #[test]
    fn the_canvas_origin_is_carried_into_the_result() {
        let r = Remap::for_switch((0, 0), (1920, 1080), (-1920, 0), (1920, 1080));
        assert_eq!(r.apply(300, 200), (-1620, 200));
    }

    #[test]
    fn a_smaller_sixteen_ten_display_is_scaled_and_barred() {
        let r = Remap::for_switch((1920, 0), (1280, 800), (0, 0), (1920, 1080));
        assert_eq!(letterbox((1280, 800), (1920, 1080)), (96, 0, 1824, 1080));
        assert_eq!(r.apply(1920, 0), (96, 0));
        assert_eq!(r.apply(1920 + 640, 400), (960, 540));
        assert_eq!(r.apply(1920 + 1279, 799), (1822, 1078));
    }

    #[test]
    fn a_point_off_the_new_display_stays_off_the_picture() {
        let r = Remap::for_switch((1920, 0), (1280, 800), (0, 0), (1920, 1080));
        assert_eq!(r.apply(1920 - 1000, 400), (-1254, 540));
        assert_eq!(r.apply(1920 + 1280, 400), (1824, 540), "just past the edge");
        assert_eq!(r.apply(1919, -1), (94, -2));
    }

    #[test]
    fn an_odd_sized_window_keeps_every_pixel_where_it_was() {
        let r = Remap::for_switch((13, 4), (1697, 955), (13, 4), (1696, 954));
        for v in [0, 1, 700, 1695] {
            assert_eq!(r.apply(13 + v, 4), (13 + v, 4));
        }
    }

    #[test]
    fn a_bigger_display_scales_down_with_no_bars() {
        let r = Remap::for_switch((0, 0), (3840, 2160), (0, 0), (1920, 1080));
        assert_eq!(r.apply(0, 0), (0, 0));
        assert_eq!(r.apply(1920, 1080), (960, 540));
        assert_eq!(r.apply(3839, 2159), (1919, 1079));
    }
}

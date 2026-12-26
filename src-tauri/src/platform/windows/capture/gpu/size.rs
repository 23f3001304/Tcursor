const SETTLED_MS: u64 = 250;

#[derive(Default)]
pub struct SizeWatch {
    told: Option<(u32, u32)>,
    now: (u32, u32),
    since: u64,
}

impl SizeWatch {
    pub fn saw(&mut self, dims: (u32, u32), at_ms: u64) {
        if dims != self.now {
            (self.now, self.since) = (dims, at_ms);
        }
    }

    pub fn settled(&mut self, now_ms: u64) -> Option<(u64, (u32, u32))> {
        let waiting = self.told.is_some() && now_ms < self.since + SETTLED_MS;
        if waiting || self.now == (0, 0) || self.told == Some(self.now) {
            return None;
        }
        self.told = Some(self.now);
        Some((self.since, self.now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_size_is_told_at_once() {
        let mut s = SizeWatch::default();
        assert_eq!(s.settled(0), None);
        s.saw((800, 600), 40);
        assert_eq!(s.settled(40), Some((40, (800, 600))));
        assert_eq!(s.settled(900), None);
    }

    #[test]
    fn a_window_being_dragged_larger_is_told_once_it_has_stopped() {
        let mut s = SizeWatch::default();
        s.saw((800, 600), 0);
        s.settled(0);
        for i in 1..20u32 {
            let t = u64::from(i) * 16;
            s.saw((800 + i, 600), t);
            assert_eq!(s.settled(t), None);
        }
        assert_eq!(s.settled(19 * 16 + 249), None);
        assert_eq!(s.settled(19 * 16 + 250), Some((19 * 16, (819, 600))));
    }

    #[test]
    fn a_size_that_came_and_went_is_never_told() {
        let mut s = SizeWatch::default();
        s.saw((800, 600), 0);
        s.settled(0);
        s.saw((900, 600), 100);
        s.saw((800, 600), 150);
        assert_eq!(s.settled(1000), None);
    }
}

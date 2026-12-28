use super::{Cover, Layer, NONE, SOME, SPOTS};

// What a tile wants to know when all its faces are laid.
impl Cover {
    // How deep the nearest solid thing in a pixel is. None when there is none.
    pub fn nearest(&self, pixel: usize) -> Option<f32> {
        (self.one[pixel] != NONE).then_some(self.ends[pixel][1])
    }

    // INVARIANT: to be called once after every face of the tile is laid, before `through`. The layers go
    // from far to near.
    pub fn order(&mut self) {
        self.layers.sort_unstable_by(|a, b| {
            let deep = a.deep.total_cmp(&b.deep);
            a.pixel.cmp(&b.pixel).then(deep).then(a.face.cmp(&b.face))
        });
    }

    // The one face over a whole pixel, NONE when nothing is there. No answer when there are several.
    pub fn one(&self, pixel: usize) -> Option<u32> {
        match self.one[pixel] {
            SOME => {
                let ids = &self.spots[pixel].0;
                ids.iter().all(|v| *v == ids[0]).then_some(ids[0])
            }
            id => Some(id),
        }
    }

    pub fn ids(&self, pixel: usize) -> [u32; SPOTS] {
        match self.one[pixel] {
            SOME => self.spots[pixel].0,
            id => [id; SPOTS],
        }
    }

    // How deep a layer is at one of its spots. INVARIANT: the spots of something that moves are looked at at other
    // times, so which of two layers is nearer can be told for one spot, but not for the whole pixel.
    pub fn at(&self, l: &Layer, spot: usize) -> f32 {
        match l.each {
            NONE => l.deep,
            i => self.each[i as usize][spot],
        }
    }

    pub fn seen_through(&self) -> bool {
        !self.layers.is_empty()
    }

    pub fn through(&self, pixel: usize) -> &[Layer] {
        let p = pixel as u32;
        let from = self.layers.partition_point(|l| l.pixel < p);
        let n = self.layers[from..]
            .iter()
            .take_while(|l| l.pixel == p)
            .count();
        &self.layers[from..from + n]
    }
}

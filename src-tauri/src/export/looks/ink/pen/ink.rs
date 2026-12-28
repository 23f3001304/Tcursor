use super::own::Own;
use super::shots::{shots, Side};
use super::Pen;
use crate::export::looks::ink::atlas::sheet;
use bytemuck::{Pod, Zeroable};
use std::sync::Arc;

// One drawn thing for the graphics card, as `ink.wgsl` reads it: thirteen vec4 per instance. The
// last two are for letters with a texture of their own.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Quad(pub [[f32; 4]; 13]);

// Emoji with their colours: RGBA, the opacity in the colours. Empty when there are none.
#[derive(Default)]
pub struct Pictures {
    pub size: (u32, u32),
    pub data: Vec<u8>,
}

// The letters as a distance field, one byte per texel. Two atlases with one id are the same.
pub struct Atlas {
    pub id: u32,
    pub size: (u32, u32),
    pub data: Vec<u8>,
    pub pictures: Pictures,
}

impl Atlas {
    pub fn bytes(&self) -> usize {
        self.data.len() + self.pictures.data.len()
    }
}

pub struct Ink {
    pub quads: Vec<Quad>,
    // Where each picture of a movement ends among them. There is one when nothing moves.
    pub shots: Vec<usize>,
    pub atlas: Arc<Atlas>,
    pub own: Option<Arc<Own>>,
}

impl Pen {
    // Letters get their place in the atlas here, when all of them are known.
    pub fn done(mut self) -> Ink {
        if self.quads.is_empty() {
            let atlas = Atlas {
                id: 0,
                size: (1, 1),
                data: vec![0],
                pictures: Pictures::default(),
            };
            return Ink {
                quads: self.quads,
                shots: vec![0],
                atlas: Arc::new(atlas),
                own: self.own,
            };
        }
        let sheet = sheet(&self.cells);
        for (quad, key) in self.letters {
            let q = &mut self.quads[quad as usize].0;
            let Some(p) = sheet.at.get(&key) else {
                q[5..7].fill([0.0; 4]);
                continue;
            };
            let [x, y, size, _] = q[2];
            let f = p.frame.map(|v| v * size);
            q[2] = [x + f[0], y + f[1], x + f[2], y + f[3]];
            q[3] = p.on;
            q[1][3] = 2.0 * p.reach * size;
        }
        let (quads, shots) = match self.again {
            None => (self.quads, vec![self.marks.len()]),
            Some(at) => {
                let (a, b) = self.quads.split_at(at);
                let (ma, mb) = self.marks.split_at(at);
                let (ua, ub) = self.units.split_at(at);
                let side = |quads, marks, units| Side {
                    quads,
                    marks,
                    units,
                };
                shots(
                    side(a, ma, ua),
                    side(b, mb, ub),
                    self.page.size,
                    self.page.k,
                )
            }
        };
        Ink {
            quads,
            shots,
            atlas: sheet.atlas.clone(),
            own: self.own,
        }
    }
}

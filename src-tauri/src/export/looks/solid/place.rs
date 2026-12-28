pub type P3 = [f32; 3];

pub fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn by(a: P3, k: f32) -> P3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: P3, b: P3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn long(a: P3) -> f32 {
    dot(a, a).sqrt()
}

// The same way, one unit long. Something without a length points up.
pub fn unit(a: P3) -> P3 {
    let l = long(a);
    match l > 1e-12 && l.is_finite() {
        true => by(a, 1.0 / l),
        false => [0.0, 1.0, 0.0],
    }
}

pub fn mix(a: P3, b: P3, t: f32) -> P3 {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

// Where a thing stands, how it is turned and how large it is: three rows of x, y, z and shift. x
// goes to the right, y up and z towards the one who looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place(pub [[f32; 4]; 3]);

impl Default for Place {
    fn default() -> Self {
        Place::STILL
    }
}

impl Place {
    pub const STILL: Place = Place([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);

    pub fn at([x, y, z]: P3) -> Place {
        Place([[1.0, 0.0, 0.0, x], [0.0, 1.0, 0.0, y], [0.0, 0.0, 1.0, z]])
    }

    pub fn sized([x, y, z]: P3) -> Place {
        Place([[x, 0.0, 0.0, 0.0], [0.0, y, 0.0, 0.0], [0.0, 0.0, z, 0.0]])
    }

    // Turned around x, then around y, then around z, in degrees.
    pub fn turned(by: P3) -> Place {
        let [(sx, cx), (sy, cy), (sz, cz)] = by.map(|v| v.to_radians().sin_cos());
        let x = Place([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, cx, -sx, 0.0],
            [0.0, sx, cx, 0.0],
        ]);
        let y = Place([
            [cy, 0.0, sy, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [-sy, 0.0, cy, 0.0],
        ]);
        let z = Place([
            [cz, -sz, 0.0, 0.0],
            [sz, cz, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]);
        z.after(&y).after(&x)
    }

    // A turn as a file keeps it: x, y, z, w of a quaternion.
    pub fn spun(q: [f32; 4]) -> Place {
        let l = q.iter().map(|v| v * v).sum::<f32>().sqrt();
        if l < 1e-9 || !l.is_finite() {
            return Place::STILL;
        }
        let [x, y, z, w] = q.map(|v| v / l);
        Place([
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - z * w),
                2.0 * (x * z + y * w),
                0.0,
            ],
            [
                2.0 * (x * y + z * w),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - x * w),
                0.0,
            ],
            [
                2.0 * (x * z - y * w),
                2.0 * (y * z + x * w),
                1.0 - 2.0 * (x * x + y * y),
                0.0,
            ],
        ])
    }

    // First `first`, then this.
    pub fn after(&self, first: &Place) -> Place {
        let (a, b) = (&self.0, &first.0);
        Place([0, 1, 2].map(|r| {
            [0, 1, 2, 3].map(|c| {
                let own = if c == 3 { a[r][3] } else { 0.0 };
                a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + own
            })
        }))
    }

    pub fn put(&self, p: P3) -> P3 {
        self.0
            .map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3])
    }

    pub fn column(&self, c: usize) -> P3 {
        self.0.map(|r| r[c])
    }

    // How a normal is turned by it: square to the surface, also when that was squeezed or mirrored.
    pub fn leaning(&self) -> [P3; 3] {
        let [x, y, z] = [0, 1, 2].map(|c| self.column(c));
        let all = [cross(y, z), cross(z, x), cross(x, y)];
        let way = if dot(x, all[0]) < 0.0 { -1.0 } else { 1.0 };
        [0, 1, 2].map(|r| [0, 1, 2].map(|c| all[c][r] * way))
    }

    // The way back. Something without any width stays flat.
    pub fn undone(&self) -> Place {
        let [x, y, z, at] = [0, 1, 2, 3].map(|c| self.column(c));
        let rows = [cross(y, z), cross(z, x), cross(x, y)];
        let all = dot(x, rows[0]);
        let k = if all.abs() > 1e-30 { 1.0 / all } else { 0.0 };
        Place(rows.map(|r| {
            let r = by(r, k);
            [r[0], r[1], r[2], -dot(r, at)]
        }))
    }

    // Left and right are swapped, and with them the outside and the inside.
    pub fn mirrored(&self) -> bool {
        dot(self.column(0), cross(self.column(1), self.column(2))) < 0.0
    }

    pub fn sound(&self) -> bool {
        self.0.iter().flatten().all(|v| v.is_finite())
    }
}

pub fn lean(m: &[P3; 3], n: P3) -> P3 {
    unit(m.map(|r| dot(r, n)))
}

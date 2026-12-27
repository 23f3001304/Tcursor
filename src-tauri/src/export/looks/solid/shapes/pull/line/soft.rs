use super::P2;

// Only a corner that turns more than this is made round.
const SHARP: f32 = 0.42;
const STEPS: usize = 7;

fn mix(a: P2, b: P2, t: f32) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn turn(a: P2, p: P2, b: P2) -> f32 {
    let (u, w) = ([p[0] - a[0], p[1] - a[1]], [b[0] - p[0], b[1] - p[1]]);
    (u[0] * w[1] - u[1] * w[0]).atan2(u[0] * w[0] + u[1] * w[1])
}

struct Track<'a> {
    line: &'a [P2],
    // How far along the outline each point lies.
    at: Vec<f32>,
    whole: f32,
}

impl Track<'_> {
    fn point(&self, s: f32) -> P2 {
        let s = s.rem_euclid(self.whole);
        let i = self.at.partition_point(|v| *v <= s).max(1) - 1;
        let n = self.line.len();
        let next = if i + 1 < n {
            self.at[i + 1]
        } else {
            self.whole
        };
        let t = (s - self.at[i]) / (next - self.at[i]).max(1e-12);
        mix(self.line[i], self.line[(i + 1) % n], t.clamp(0.0, 1.0))
    }
}

// An outline with its corners made round, so that the light runs on over them.
pub fn soft(line: &[P2], round: f32) -> Vec<P2> {
    let n = line.len();
    let turns: Vec<f32> = (0..n)
        .map(|i| turn(line[(i + n - 1) % n], line[i], line[(i + 1) % n]))
        .collect();
    let corners: Vec<usize> = (0..n).filter(|i| turns[*i].abs() > SHARP).collect();
    if round < 1e-7 || corners.is_empty() {
        return line.to_vec();
    }
    let mut at = vec![0.0f32];
    for i in 0..n {
        let (a, b) = (line[i], line[(i + 1) % n]);
        at.push(at[i] + (b[0] - a[0]).hypot(b[1] - a[1]));
    }
    let whole = at.pop().unwrap_or(0.0);
    let track = Track { line, at, whole };
    let c = corners.len();
    let gap = |k: usize| match c {
        1 => whole,
        _ => (track.at[corners[(k + 1) % c]] - track.at[corners[k]]).rem_euclid(whole),
    };
    let cuts: Vec<f32> = (0..c)
        .map(|k| {
            let want = round * 1.5 * (turns[corners[k]].abs() / 2.0).tan().min(1.8);
            want.min(gap(k) * 0.46).min(gap((k + c - 1) % c) * 0.46)
        })
        .collect();
    let mut out = vec![];
    for k in 0..c {
        let (i, cut) = (corners[k], cuts[k]);
        let (a, p, b) = (
            track.point(track.at[i] - cut),
            line[i],
            track.point(track.at[i] + cut),
        );
        for s in 0..=STEPS {
            let t = s as f32 / STEPS as f32;
            out.push(mix(mix(a, p, t), mix(p, b, t), t));
        }
        // The rest of the way to the next corner stays as it is.
        let end = gap(k) - cuts[(k + 1) % c];
        for step in 1..n {
            let j = (i + step) % n;
            let far = (track.at[j] - track.at[i]).rem_euclid(whole);
            if j == corners[(k + 1) % c] || far >= end {
                break;
            }
            if far > cut {
                out.push(line[j]);
            }
        }
    }
    out
}

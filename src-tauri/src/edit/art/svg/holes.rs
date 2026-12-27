use crate::edit::art::shape::{Contour, Outline, P};

// INVARIANT: with "evenodd" an outline inside of another one is a hole whichever way it goes around. The pen
// tells holes by their way, so each one is made to go against the one around it.
pub fn holes(o: Outline) -> Outline {
    let flat = o.flat(0.5);
    let turn = |p: &[P]| -> f32 {
        p.windows(2)
            .map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1])
            .sum()
    };
    let inside = |p: P, on: &[P]| {
        let mut odd = false;
        let ends = on.iter().zip(on.iter().cycle().skip(1));
        for (a, b) in ends {
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                odd = !odd;
            }
        }
        odd
    };
    let deep = |i: usize| {
        let others = flat.iter().enumerate().filter(|(j, _)| *j != i);
        others.filter(|(_, on)| inside(flat[i][0], on)).count()
    };
    let one = |(i, c): (usize, Contour)| {
        let right = turn(&flat[i]) >= 0.0;
        if right == (deep(i) % 2 == 0) {
            c
        } else {
            c.reversed()
        }
    };
    Outline(o.0.into_iter().enumerate().map(one).collect())
}

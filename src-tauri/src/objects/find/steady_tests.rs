use super::*;

const SIZE: (usize, usize) = (64, 48);

fn noise(seed: u32) -> impl FnMut(i32) -> i32 {
    let mut n = seed | 1;
    move |most| {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (n >> 16) as i32 % (2 * most + 1) - most
    }
}

fn picture(light: i32, seed: u32) -> Vec<u8> {
    let mut by = noise(seed);
    (0..SIZE.0 * SIZE.1 * 3)
        .map(|_| (light + by(3)) as u8)
        .collect()
}

#[test]
fn an_edge_that_rests_does_not_flicker() {
    let (mut s, mut by) = (Steady::default(), noise(7));
    let (mut most, mut least) = (0, 255);
    for i in 0..60 {
        let told = (128 + by(40)) as u8;
        let got = s.next(&picture(120, i), SIZE, vec![told; SIZE.0 * SIZE.1]);
        if i > 20 {
            (most, least) = (most.max(got[500]), least.min(got[500]));
        }
    }
    assert!(most - least < 45, "from {least} to {most}, told 80 of 255");
}

#[test]
fn where_the_picture_changes_the_new_shape_counts_at_once() {
    let mut s = Steady::default();
    s.next(&picture(120, 1), SIZE, vec![0; SIZE.0 * SIZE.1]);
    let mut half = picture(120, 2);
    let from = half.len() / 2;
    half[from..].iter_mut().for_each(|v| *v = 240);
    let got = s.next(&half, SIZE, vec![255; SIZE.0 * SIZE.1]);
    assert!(got[100] < 60, "it is still the old picture there");
    assert_eq!(*got.last().unwrap(), 255);
}

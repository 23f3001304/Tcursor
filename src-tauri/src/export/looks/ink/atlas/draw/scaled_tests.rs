use super::*;

fn board(size: usize) -> Image {
    let one = |i: usize| match (i % size + i / size) % 2 {
        0 => [200, 100, 0, 200],
        _ => [0, 0, 0, 0],
    };
    Image {
        size: [size, size],
        data: (0..size * size).flat_map(one).collect(),
    }
}

#[test]
fn a_picture_at_its_own_size_stays_as_it_is_with_an_empty_rim() {
    let of = board(6);
    let out = scaled(&of, [-1.0, -1.0], [6.0, 6.0], [8, 8]);
    let at = |x: usize, y: usize| &out[(y * 8 + x) * 4..(y * 8 + x) * 4 + 4];
    assert_eq!(at(0, 3), [0; 4]);
    assert_eq!(at(7, 7), [0; 4]);
    for y in 0..6 {
        for x in 0..6 {
            assert_eq!(
                at(x + 1, y + 1),
                &of.data[(y * 6 + x) * 4..(y * 6 + x) * 4 + 4]
            );
        }
    }
}

#[test]
fn a_smaller_one_has_the_mean_of_what_lies_under_it() {
    let out = scaled(&board(64), [0.0, 0.0], [8.0, 8.0], [8, 8]);
    for p in out.chunks_exact(4) {
        assert_eq!(p, [100, 50, 0, 100]);
    }
}

#[test]
fn a_larger_one_goes_softly_from_one_to_the_next() {
    let of = Image {
        size: [2, 1],
        data: vec![0, 0, 0, 255, 255, 255, 255, 255],
    };
    let out = scaled(&of, [0.0, 0.0], [100.0, 1.0], [100, 1]);
    let row: Vec<i32> = out.chunks_exact(4).map(|p| p[0] as i32).collect();
    assert!(
        out.chunks_exact(4).all(|p| p[3] == 255),
        "it has no soft rim"
    );
    assert_eq!((row[0], row[99]), (0, 255));
    assert!(
        row.windows(2).all(|w| (0..=6).contains(&(w[1] - w[0]))),
        "{row:?}"
    );
}

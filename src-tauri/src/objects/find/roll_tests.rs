use super::*;
use crate::objects::fake::{thing, Place};

#[test]
fn a_picture_is_on_show_from_its_first_moment_on() {
    for nth in [0, 1, 2, 3, 59, 60, 61, 1234] {
        let ms = first_ms(nth);
        assert_eq!(nth_at(ms), nth, "{ms}");
        assert!(nth == 0 || nth_at(ms - 1) == nth - 1);
    }
}

#[test]
fn it_goes_back_through_the_same_pictures() {
    let Some(p) = Place::new("roll").with(60, |i| Some((60.0 + i as f32, 90.0))) else {
        return;
    };
    let roll = Roll::open(&p.1, &thing((0.0, 0.0), 0, 2000), Look::Colour).unwrap();
    let (mut ahead, mut back) = (Vec::new(), Vec::new());
    roll.run(20, 90, &mut |nth, px| {
        ahead.push((nth, px.to_vec()));
        Ok(true)
    })
    .unwrap();
    roll.back(90, 20, &mut |nth, px| {
        back.push((nth, px.to_vec()));
        Ok(true)
    })
    .unwrap();
    assert_eq!((ahead[0].0, ahead.last().unwrap().0), (20, 90));
    back.reverse();
    assert!(back.len() < ahead.len(), "the same picture comes only once");
    for (nth, px) in &back {
        let own = &ahead[(nth - 20) as usize];
        assert!(own.0 == *nth && own.1 == *px, "{nth}");
    }
}

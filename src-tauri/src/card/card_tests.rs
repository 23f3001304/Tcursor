use super::*;

const PICTURE: Need = Need {
    least: 2600,
    most: 6000,
};

fn card(gb: u32, free: u32) -> Card {
    Card {
        all: gb * 1024,
        free,
    }
}

#[test]
fn it_takes_what_is_free_and_leaves_some_of_it() {
    assert_eq!(card(16, 15000).way(PICTURE), Way::Card(6000));
    assert_eq!(card(16, 7000).way(PICTURE), Way::Card(7000 - 2560));
    assert_eq!(card(8, 5000).way(PICTURE), Way::Card(5000 - 1365));
}

#[test]
fn without_room_it_does_not_begin() {
    let c = card(16, 4000);
    assert_eq!(c.way(PICTURE), Way::Full(c));
    let c = card(4, 900);
    assert_eq!(c.way(PICTURE), Way::Full(c));
    assert_eq!(card(2, 100).room(), 0);
}

#[test]
fn what_it_says_has_the_numbers() {
    let said = full(&card(16, 1229), "a picture", 2600);
    assert!(said.contains("1.2 of 16 GB free"), "{said}");
    assert!(said.contains("about 5.0 GB"), "{said}");
}

#[test]
fn what_this_computer_says_of_its_card_makes_sense() {
    let Some(c) = crate::platform::card() else {
        eprintln!("SKIPPED: nothing is known of a graphics card here");
        return;
    };
    assert!(c.all >= 256 && c.free <= c.all, "{c:?}");
}

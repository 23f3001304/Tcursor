use super::*;
use crate::shoot::browser::fake::far;

const SOON: Duration = Duration::from_secs(5);

#[test]
fn long_and_short_messages_go_both_ways() {
    let port = far(|mut f| {
        while let Some((1, text)) = f.hear() {
            f.say(&text);
        }
    });
    let mut w = Wire::open(port, "/devtools/page/1").unwrap();
    for n in [0, 1, 125, 126, 65_535, 65_536, 300_000] {
        let text = "ä".repeat(n / 2) + &"x".repeat(n % 2);
        w.say(&text).unwrap();
        assert_eq!(w.hear(SOON).unwrap(), Some(text), "{n}");
    }
}

#[test]
fn a_message_in_pieces_is_put_together_and_a_ping_is_answered() {
    let port = far(|mut f| {
        f.piece(false, 1, b"{\"a\":");
        f.piece(true, 9, b"still there?");
        f.piece(true, 0, b"1}");
        assert_eq!(f.hear(), Some((10, "still there?".into())));
        f.say("thanks");
        f.hear();
    });
    let mut w = Wire::open(port, "/").unwrap();
    assert_eq!(w.hear(SOON).unwrap().as_deref(), Some("{\"a\":1}"));
    assert_eq!(w.hear(SOON).unwrap().as_deref(), Some("thanks"));
}

#[test]
fn silence_is_no_error_but_a_closed_line_is() {
    let port = far(|mut f| {
        f.hear();
    });
    let mut w = Wire::open(port, "/").unwrap();
    assert_eq!(w.hear(Duration::from_millis(20)).unwrap(), None);
    w.say("bye").unwrap();
    assert_eq!(w.hear(SOON), Err(GONE.into()));
}

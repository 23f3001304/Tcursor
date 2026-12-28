use crate::sound::dsp::space::room::Room;
use crate::sound::music::play::Group::*;
use crate::sound::music::style::parts::*;
use crate::sound::music::style::{Role, Style};
use crate::sound::music::voice::drums::{Drum, Kit};
use crate::sound::music::voice::Voice;

pub const LOFI: Style = Style {
    key: "lofi",
    pace: (74.0, 82.0, 91.0),
    minor: false,
    homes: &[5, 3, 0, 10, 8],
    main: &["2m9 513 1maj9 6m9", "4maj9 3m7 2m9 1maj9"],
    other: &["4maj9 3m7 6m9 513", "6m9 2m9 4maj9 5sus"],
    close: "2m9 513 1maj9",
    bars: 1,
    swing: 0.3,
    kit: Kit::Dusty,
    beats: &[
        beat(
            Drum::Kick,
            0.46,
            (0.0, 0.0),
            [
                "",
                "8......5..7.....8.........7..4..",
                "9......5..7.....9..4......8..5..",
            ],
        ),
        beat(
            Drum::Snare,
            0.5,
            (-3.0, 0.0),
            ["", "....7.......7...", "....8.......8..2....8..2....8..."],
        ),
        beat(
            Drum::Hat,
            0.32,
            (-14.0, 0.2),
            ["5...4...5...4...", "6.4.6.4.6.4.6.4.", "7.4.6.437.4.6.4."],
        ),
        beat(
            Drum::Shaker,
            0.8,
            (-18.0, -0.3),
            ["", "", "..5...5...5...5."],
        ),
    ],
    layers: &[
        layer(
            Keys,
            Voice::Rhodes,
            Role::Chord,
            choir(4, 51, 72),
            ["6---------------", "7------.5-------", "7-----..5--.4---"],
        ),
        layer(
            Keys,
            Voice::Nylon,
            Role::Each(&[1, 3, 2, 4, 3, 1]),
            choir(3, 60, 79),
            ["....4---....3---", "....5-..4---..4-", "..5-..4-5-..4-3-"],
        )
        .at(-3.0, 0.3)
        .when(0.6, 1.0),
        layer(
            Bass,
            Voice::SubBass,
            Role::Low,
            choir(1, 33, 48),
            ["7---------------", "8------57-----..", "8------57---..6a"],
        )
        .when(0.36, 1.0),
        layer(
            Tune,
            Voice::Felt,
            Role::Tune(&[
                "..6-5---4-------....5---6-------",
                "6-----5-..4-5-----------........",
            ]),
            choir(1, 67, 83),
            NONE,
        )
        .when(0.7, 1.0),
        layer(Bed, Voice::Pad, Role::Held, choir(3, 57, 76), NONE).when(0.0, 0.62),
    ],
    fill: Some((Drum::Snare, "..........3..45.")),
    big: 0.0,
    room: Room {
        secs: 1.1,
        size: 0.7,
        dark: 0.55,
        before: 0.01,
        low_cut: 260.0,
    },
    echo_beats: 0.75,
    mix: [
        strip(-6.0, 0.0, 0.08, 0.0, DRUM_CUT),
        strip(-7.0, 0.4, 0.0, 0.0, BASS_CUT).wide(0.0),
        strip(-6.5, 0.3, 0.16, 0.06, KEYS_CUT),
        strip(-16.0, 0.4, 0.3, 0.0, BED_CUT),
        strip(-10.5, 0.1, 0.3, 0.16, TUNE_CUT),
        strip(-22.0, 0.0, 0.3, 0.0, AIR_CUT),
    ],
    dark: 1.3,
};

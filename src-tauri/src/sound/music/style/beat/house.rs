use crate::sound::dsp::space::room::Room;
use crate::sound::music::play::Group::*;
use crate::sound::music::style::parts::*;
use crate::sound::music::style::{Role, Style};
use crate::sound::music::voice::drums::{Drum, Kit};
use crate::sound::music::voice::Voice;

pub const HOUSE: Style = Style {
    key: "house",
    pace: (117.0, 121.0, 126.0),
    minor: true,
    homes: &[9, 7, 5, 0, 2],
    main: &["1m9 b6maj9 b3maj7 b7add9", "1m9 4m9 b6maj7 b76"],
    other: &["b6maj9 b7add9 1m9 b3maj7", "4m9 1m9 b6maj7 b7add9"],
    close: "b6maj9 b7add9 1m9",
    bars: 1,
    swing: 0.1,
    kit: Kit::House,
    beats: &[
        beat(
            Drum::Kick,
            0.48,
            (0.0, 0.0),
            ["", "9...9...9...9...", "9...9...9...9..."],
        ),
        beat(
            Drum::Clap,
            0.55,
            (-8.0, 0.0),
            ["", "....8.......8...", "....9.......9..2"],
        ),
        beat(
            Drum::Hat,
            0.35,
            (-15.0, 0.2),
            ["..5...5...5...5.", "3.4.3.4.3.4.3.4.", "4253425342534254"],
        ),
        beat(
            Drum::Open,
            0.6,
            (-13.0, -0.15),
            ["", "..6...6...6...6.", "..7...7...7...7."],
        ),
        beat(
            Drum::Shaker,
            0.76,
            (-17.0, -0.4),
            ["", "", "4364436443644364"],
        ),
        beat(
            Drum::Wood,
            0.82,
            (-19.0, 0.5),
            ["", "", "...5.....4....5.......4..5......"],
        ),
    ],
    layers: &[
        layer(
            Keys,
            Voice::Stab,
            Role::Chord,
            choir(4, 57, 77),
            ["7-........5-....", "7-.6-.....7-....", "8-.6-..5-.7-..4-"],
        ),
        layer(
            Keys,
            Voice::Rhodes,
            Role::Chord,
            choir(4, 52, 72),
            ["6---------------", "6-------5-------", "6-----5-----4---"],
        )
        .at(-3.0, 0.0),
        layer(Bed, Voice::Pad, Role::Held, choir(4, 57, 81), NONE),
        layer(
            Bass,
            Voice::RoundBass,
            Role::Low,
            choir(1, 31, 46),
            ["7---------------", "..8-..7-..8-..7a", "..8-..7o..8-.67a"],
        )
        .when(0.48, 1.0),
        layer(
            Tune,
            Voice::Pluck,
            Role::Tune(&[
                "7..6..5.....5.6.7..5............",
                "..6..5..7.......4.5..6..........",
            ]),
            choir(1, 69, 86),
            NONE,
        )
        .when(0.78, 1.0),
        layer(Air, Voice::Air, Role::Held, choir(2, 74, 90), NONE).when(0.0, 0.6),
    ],
    fill: Some((Drum::Clap, "..........4.5.67")),
    big: 0.3,
    room: Room {
        secs: 1.6,
        size: 0.9,
        dark: 0.35,
        before: 0.015,
        low_cut: 300.0,
    },
    echo_beats: 0.75,
    mix: [
        strip(-5.0, 0.0, 0.05, 0.0, DRUM_CUT),
        strip(-7.0, 0.7, 0.0, 0.0, BASS_CUT).wide(0.0),
        strip(-9.0, 0.45, 0.2, 0.2, KEYS_CUT),
        strip(-13.5, 0.75, 0.25, 0.0, BED_CUT).wide(1.3),
        strip(-13.0, 0.25, 0.3, 0.35, TUNE_CUT),
        strip(-20.0, 0.5, 0.5, 0.0, AIR_CUT).wide(1.3),
    ],
    dark: 0.0,
};

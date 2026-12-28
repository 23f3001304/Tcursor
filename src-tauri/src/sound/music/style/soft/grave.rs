use crate::sound::dsp::space::room::Room;
use crate::sound::music::play::Group::*;
use crate::sound::music::style::parts::*;
use crate::sound::music::style::{Role, Style};
use crate::sound::music::voice::drums::{Drum, Kit};
use crate::sound::music::voice::Voice;

pub const CINEMATIC: Style = Style {
    key: "cinematic",
    pace: (88.0, 100.0, 113.0),
    minor: true,
    homes: &[2, 0, 4, 9, 7],
    main: &["1madd9 b6maj7 b3add9 b7add9", "1madd9 4m7 b6add9 b7"],
    other: &["b6maj7 b7 1madd9 5m7", "4m7 b6maj7 1madd9 b7"],
    close: "b6add9 b7 1madd9",
    bars: 2,
    swing: 0.0,
    kit: Kit::Big,
    beats: &[
        beat(
            Drum::Low,
            0.5,
            (0.0, 0.0),
            ["", "8...............", "9.........5.6..."],
        ),
        beat(
            Drum::Tom,
            0.62,
            (-7.0, 0.0),
            ["", "......4...4.....", "..4.5...4.5..45."],
        ),
        beat(Drum::Kick, 0.75, (-2.0, 0.0), ["", "", "8.......8......."]),
        beat(
            Drum::Clock,
            0.28,
            (-13.0, 0.25),
            ["5.4.5.4.5.4.5.4.", "5.4.5.4.5.4.5.4.", "5.4.5.4.5.4.5.4."],
        ),
        beat(Drum::Snare, 0.8, (-9.0, 0.0), ["", "", "........7......."]),
    ],
    layers: &[
        layer(
            Keys,
            Voice::PulseBass,
            Role::Each(&[0, 0, 1, 0, 2, 0, 1, 0]),
            choir(3, 45, 64),
            ["7.4.5.4.6.4.5.4.", "7454645474546454", "8564756485647565"],
        ),
        layer(
            Keys,
            Voice::Piano,
            Role::Chord,
            choir(4, 50, 74),
            [
                "6---------------................",
                "6---------------5---------------",
                "7---------------6-------5-------",
            ],
        )
        .at(-3.0, 0.0),
        layer(Bed, Voice::Strings, Role::Held, choir(4, 55, 81), NONE).when(0.4, 1.0),
        layer(Bed, Voice::Pad, Role::Held, choir(3, 50, 69), NONE).at(-3.0, 0.0),
        layer(
            Bass,
            Voice::DeepBass,
            Role::Low,
            choir(1, 28, 43),
            ["7---------------", "7---------------", "8---------6-----"],
        ),
        layer(
            Tune,
            Voice::Strings,
            Role::Tune(&[
                "7-----------5---6---------------",
                "6-------7-------5---------------",
            ]),
            choir(1, 69, 84),
            NONE,
        )
        .when(0.78, 1.0),
    ],
    fill: Some((Drum::Low, "........5.6.7.78")),
    big: 1.0,
    room: Room {
        secs: 2.8,
        size: 1.4,
        dark: 0.35,
        before: 0.028,
        low_cut: 170.0,
    },
    echo_beats: 0.75,
    mix: [
        strip(-6.0, 0.0, 0.22, 0.0, DRUM_CUT),
        strip(-8.5, 0.35, 0.03, 0.0, BASS_CUT).wide(0.3),
        strip(-7.0, 0.15, 0.22, 0.08, KEYS_CUT),
        strip(-9.0, 0.2, 0.35, 0.0, BED_CUT).wide(1.2),
        strip(-11.5, 0.0, 0.4, 0.1, TUNE_CUT),
        strip(-15.0, 0.0, 0.4, 0.0, AIR_CUT),
    ],
    dark: 0.8,
};

pub const SERIOUS: Style = Style {
    key: "serious",
    pace: (68.0, 80.0, 93.0),
    minor: true,
    homes: &[0, 2, 9, 7, 5],
    main: &["1madd9 b6maj7 4m9 b7add9", "1madd9 b3maj7 b6maj7 5sus"],
    other: &["b3maj7 b7add9 4m6 5sus", "b6maj7 4m9 1madd9 b7add9"],
    close: "b6maj7 5sus 1madd9",
    bars: 1,
    swing: 0.0,
    kit: Kit::Big,
    beats: &[
        beat(
            Drum::Clock,
            0.3,
            (-8.0, 0.2),
            ["5...3...4...3...", "5.3.4.3.5.3.4.3.", "5.3.4.3.5.3.4.3."],
        ),
        beat(
            Drum::Low,
            0.55,
            (-3.0, 0.0),
            ["", "6...............", "7.........4....."],
        ),
        beat(
            Drum::Brush,
            0.72,
            (-9.0, -0.15),
            ["", "........5.......", "....5.......6..."],
        ),
    ],
    layers: &[
        layer(
            Keys,
            Voice::Felt,
            Role::Each(&[0, 2, 1, 3, 2, 1, 3, 2]),
            choir(4, 53, 74),
            ["7---5---6---5---", "7-5-6-5-7-5-6-5-", "7-5-6-5-7-5-6-5-"],
        ),
        layer(
            Keys,
            Voice::Piano,
            Role::Low,
            choir(1, 41, 56),
            ["6---------------", "7---------------", "7-------5-------"],
        )
        .at(-3.0, 0.0),
        layer(Bed, Voice::Strings, Role::Held, choir(4, 55, 79), NONE).when(0.4, 1.0),
        layer(Bed, Voice::Pad, Role::Held, choir(3, 52, 70), NONE).at(-4.0, 0.0),
        layer(
            Bass,
            Voice::DeepBass,
            Role::Low,
            choir(1, 31, 46),
            ["6---------------", "7---------------", "7-------5-------"],
        )
        .when(0.38, 1.0),
        layer(
            Tune,
            Voice::Felt,
            Role::Tune(&[
                "6-------5---4---5---------------",
                "....6---5-------....5---4-------",
            ]),
            choir(1, 70, 84),
            NONE,
        )
        .when(0.74, 1.0),
    ],
    fill: None,
    big: 0.45,
    room: Room {
        secs: 2.3,
        size: 1.2,
        dark: 0.4,
        before: 0.022,
        low_cut: 200.0,
    },
    echo_beats: 0.75,
    mix: [
        strip(-12.0, 0.0, 0.2, 0.0, DRUM_CUT),
        strip(-9.0, 0.1, 0.03, 0.0, BASS_CUT).wide(0.2),
        strip(-6.0, 0.0, 0.26, 0.08, KEYS_CUT),
        strip(-10.0, 0.1, 0.35, 0.0, BED_CUT).wide(1.2),
        strip(-11.0, 0.0, 0.4, 0.15, TUNE_CUT),
        strip(-20.0, 0.0, 0.5, 0.0, AIR_CUT),
    ],
    dark: 1.1,
};

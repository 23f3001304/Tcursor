use crate::sound::dsp::space::room::Room;
use crate::sound::music::play::Group::*;
use crate::sound::music::style::parts::*;
use crate::sound::music::style::{Role, Style};
use crate::sound::music::voice::drums::{Drum, Kit};
use crate::sound::music::voice::Voice;

pub const WARM: Style = Style {
    key: "warm",
    pace: (100.0, 110.0, 119.0),
    minor: false,
    homes: &[2, 3, 5, 0, 10],
    main: &["4maj9 1maj7/3 6m9 1add9", "4maj9 5add9 6m9 1maj7/3"],
    other: &["2m9 4maj7 6m7 5sus", "6m9 4maj9 2m9 5sus"],
    close: "4maj9 5sus 1add9",
    bars: 1,
    swing: 0.0,
    kit: Kit::Round,
    beats: &[
        beat(
            Drum::Kick,
            0.48,
            (0.0, 0.0),
            ["", "8.......8.......", "9.......9.....5."],
        ),
        beat(
            Drum::Rim,
            0.5,
            (-9.0, 0.2),
            ["", "....6...........", "....6.....3.6..2"],
        ),
        beat(Drum::Clap, 0.74, (-10.0, 0.0), ["", "", "....7.......7..."]),
        beat(
            Drum::Hat,
            0.4,
            (-15.0, 0.25),
            ["..4...4...4...4.", "..6...6...6...6.", "2.7.2.7.2.7.2.73"],
        ),
        beat(
            Drum::Shaker,
            0.6,
            (-15.0, -0.35),
            ["", "5353535353535353", "6364636463646364"],
        ),
        beat(Drum::Open, 0.8, (-17.0, -0.2), ["", "", "..............6."]),
    ],
    layers: &[
        layer(
            Keys,
            Voice::Pluck,
            Role::Each(&[0, 2, 1, 3, 2, 4, 1, 3]),
            choir(4, 57, 79),
            ["7..5..6...5..4..", "7..5..6..57..4..", "8..5.36..58..5.4"],
        ),
        layer(
            Keys,
            Voice::Rhodes,
            Role::Chord,
            choir(4, 52, 74),
            ["6---------------", "6-----5---------", "7-----5---.4----"],
        )
        .at(-1.0, 0.0),
        layer(Bed, Voice::Pad, Role::Held, choir(4, 55, 79), NONE),
        layer(
            Bass,
            Voice::RoundBass,
            Role::Low,
            choir(1, 33, 48),
            ["7---------------", "8-----6-7-------", "8-..7-.67---..6a"],
        )
        .when(0.38, 1.0),
        layer(
            Tune,
            Voice::Bell,
            Role::Tune(&[
                "7---5---6-------............4-5-",
                "6-----5-7-------....5---4-------",
            ]),
            choir(1, 69, 84),
            NONE,
        )
        .when(0.78, 1.0),
        layer(Air, Voice::Air, Role::Held, choir(2, 76, 91), NONE).when(0.0, 0.6),
    ],
    fill: Some((Drum::Tom, "............4.67")),
    big: 0.2,
    room: Room {
        secs: 1.9,
        size: 1.0,
        dark: 0.35,
        before: 0.018,
        low_cut: 260.0,
    },
    echo_beats: 0.75,
    mix: [
        strip(-6.5, 0.0, 0.05, 0.0, DRUM_CUT),
        strip(-7.0, 0.45, 0.0, 0.0, BASS_CUT).wide(0.0),
        strip(-7.5, 0.22, 0.2, 0.24, KEYS_CUT),
        strip(-13.0, 0.5, 0.28, 0.0, BED_CUT).wide(1.3),
        strip(-13.0, 0.15, 0.35, 0.3, TUNE_CUT),
        strip(-20.0, 0.3, 0.5, 0.0, AIR_CUT).wide(1.3),
    ],
    dark: 0.4,
};

pub const AMBIENT: Style = Style {
    key: "ambient",
    pace: (64.0, 74.0, 86.0),
    minor: false,
    homes: &[2, 4, 9, 7, 0],
    main: &["1maj9 6m11 4maj9 1maj7/3", "4maj9 1add9/3 6m9 5sus"],
    other: &["6m9 4maj9 2m9 5sus", "2m11 4maj9 6m9 1maj7/3"],
    close: "4maj9 1maj9",
    bars: 2,
    swing: 0.0,
    kit: Kit::Light,
    beats: &[
        beat(
            Drum::Low,
            0.75,
            (-12.0, 0.0),
            ["", "", "6......................4........"],
        ),
        beat(
            Drum::Shaker,
            0.7,
            (-20.0, 0.3),
            ["", "4...2...4...2...", "4.2.3.2.4.2.3.2."],
        ),
    ],
    layers: &[
        layer(Bed, Voice::Pad, Role::Held, choir(4, 53, 77), NONE),
        layer(Bed, Voice::Strings, Role::Held, choir(3, 62, 84), NONE)
            .when(0.55, 1.0)
            .at(-5.0, 0.0),
        layer(
            Keys,
            Voice::Felt,
            Role::Each(&[0, 2, 3, 1, 4, 2, 3, 5]),
            choir(4, 55, 77),
            [
                "6-------....4---....5-----------",
                "6---4---5-------..4-5---4-------",
                "7---4-5---4-5---6---4-5-..5-4---",
            ],
        ),
        layer(
            Tune,
            Voice::Glass,
            Role::Tune(&[
                "6-------....5---5---------------",
                "....6-------5-------....4-------",
            ]),
            choir(1, 72, 88),
            NONE,
        )
        .when(0.5, 1.0),
        layer(
            Bass,
            Voice::DeepBass,
            Role::Low,
            choir(1, 33, 48),
            [
                "6-------------------------------",
                "7-------------------------------",
                "7-----------------------5-------",
            ],
        )
        .when(0.33, 1.0),
        layer(Air, Voice::Air, Role::Held, choir(3, 72, 91), NONE),
    ],
    fill: None,
    big: 0.1,
    room: Room {
        secs: 4.2,
        size: 1.6,
        dark: 0.3,
        before: 0.03,
        low_cut: 220.0,
    },
    echo_beats: 0.75,
    mix: [
        strip(-19.0, 0.0, 0.4, 0.0, DRUM_CUT),
        strip(-9.5, 0.0, 0.05, 0.0, BASS_CUT).wide(0.2),
        strip(-7.5, 0.0, 0.42, 0.25, KEYS_CUT),
        strip(-7.5, 0.0, 0.34, 0.0, BED_CUT),
        strip(-13.0, 0.0, 0.6, 0.4, TUNE_CUT),
        strip(-16.0, 0.0, 0.5, 0.0, AIR_CUT),
    ],
    dark: 0.4,
};

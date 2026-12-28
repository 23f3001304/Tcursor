use crate::sound::dsp::space::room::Room;
use crate::sound::music::play::Group::*;
use crate::sound::music::style::parts::*;
use crate::sound::music::style::{Role, Style};
use crate::sound::music::voice::drums::{Drum, Kit};
use crate::sound::music::voice::Voice;

pub const CURIOUS: Style = Style {
    key: "curious",
    pace: (94.0, 104.0, 115.0),
    minor: false,
    homes: &[0, 2, 7, 5, 9],
    main: &["1add9 2m7 6m7 4maj7", "1add9 3m7 4maj7 5sus"],
    other: &["4maj7 5sus 6m7 3m7", "6m7 2m7 4maj7 5sus"],
    close: "2m7 5sus 1add9",
    bars: 1,
    swing: 0.12,
    kit: Kit::Light,
    beats: &[
        beat(
            Drum::Kick,
            0.6,
            (-3.0, 0.0),
            ["", "7.......6.......", "8.....4.7......."],
        ),
        beat(
            Drum::Snap,
            0.5,
            (-6.0, 0.1),
            ["", "....6.......6...", "....7.......7..."],
        ),
        beat(
            Drum::Shaker,
            0.4,
            (-14.0, -0.3),
            ["..4...4...4...4.", "4.6.4.6.4.6.4.6.", "4364436443644364"],
        ),
        beat(
            Drum::Wood,
            0.45,
            (-12.0, 0.4),
            [
                "",
                "......5.....4.........5...4.....",
                "...4..6...4.5......4..6...4..5..",
            ],
        ),
    ],
    layers: &[
        layer(
            Keys,
            Voice::Pizz,
            Role::Each(&[0, 1, 2, 1, 3, 2, 1, 2]),
            choir(3, 55, 76),
            ["7...5...6...5...", "7.5.6.5.7.5.6.5.", "8.5.6.5.7.5.65.5"],
        )
        .at(0.0, -0.2),
        layer(
            Keys,
            Voice::Marimba,
            Role::Each(&[2, 0, 3, 1, 4, 2, 3]),
            choir(3, 60, 81),
            ["...5.....4..5...", "..5..5...5..4...", "..6..5.4..6..5.."],
        )
        .at(-1.0, 0.3)
        .when(0.36, 1.0),
        layer(
            Keys,
            Voice::Nylon,
            Role::Chord,
            choir(4, 50, 71),
            ["5---------------", "5-----4---------", "6-----4-..5-----"],
        )
        .at(-3.0, 0.1),
        layer(Bed, Voice::Strings, Role::Held, choir(3, 60, 81), NONE).when(0.6, 1.0),
        layer(
            Bass,
            Voice::Upright,
            Role::Low,
            choir(1, 36, 51),
            ["7-------5-------", "8-----..6---..5-", "8---..6-f---5-6a"],
        )
        .when(0.34, 1.0),
        layer(
            Tune,
            Voice::Glass,
            Role::Tune(&[
                "6---4-5---......5-4-5-----------",
                "..5-6-----5-..........4-5-------",
            ]),
            choir(1, 72, 88),
            NONE,
        )
        .when(0.72, 1.0),
    ],
    fill: Some((Drum::Wood, "........4.5.6767")),
    big: 0.1,
    room: Room {
        secs: 1.2,
        size: 0.7,
        dark: 0.35,
        before: 0.012,
        low_cut: 220.0,
    },
    echo_beats: 0.75,
    mix: [
        strip(-9.0, 0.0, 0.12, 0.0, DRUM_CUT),
        strip(-8.5, 0.2, 0.04, 0.0, BASS_CUT).wide(0.0),
        strip(-6.0, 0.0, 0.24, 0.12, KEYS_CUT),
        strip(-15.0, 0.15, 0.35, 0.0, BED_CUT).wide(1.3),
        strip(-12.0, 0.0, 0.35, 0.2, TUNE_CUT),
        strip(-20.0, 0.0, 0.5, 0.0, AIR_CUT),
    ],
    dark: 0.5,
};

pub const BRIGHT: Style = Style {
    key: "bright",
    pace: (106.0, 116.0, 128.0),
    minor: false,
    homes: &[7, 9, 2, 4, 0],
    main: &["1add9 5/7 6m7 4add9", "1add9 4add9 6m7 5sus"],
    other: &["4add9 1add9/3 2m7 5sus", "6m7 4add9 1add9 5sus"],
    close: "4add9 5sus 1add9",
    bars: 1,
    swing: 0.0,
    kit: Kit::Light,
    beats: &[
        beat(
            Drum::Kick,
            0.48,
            (0.0, 0.0),
            ["", "8.......8.......", "9..5..6.9....6.."],
        ),
        beat(
            Drum::Clap,
            0.55,
            (-6.0, 0.0),
            ["", "....7.......7...", "....8.......8..."],
        ),
        beat(
            Drum::Snap,
            0.35,
            (-9.0, 0.15),
            ["....5.......5...", "....5.......5...", "....5.......5..."],
        ),
        beat(
            Drum::Tambourine,
            0.74,
            (-15.0, 0.35),
            ["", "", "4.6.4.6.4.6.4.6."],
        ),
        beat(
            Drum::Shaker,
            0.5,
            (-15.0, -0.3),
            ["", "4353435343534353", "4364436443644364"],
        ),
    ],
    layers: &[
        layer(
            Keys,
            Voice::Kalimba,
            Role::Each(&[0, 2, 3, 1, 2, 4, 3, 2]),
            choir(4, 60, 81),
            ["7..5..5...6..5..", "7..5.6..7..5.6..", "8..6.6.57..6.65."],
        )
        .at(0.0, 0.15),
        layer(
            Keys,
            Voice::Nylon,
            Role::Chord,
            choir(4, 52, 72),
            ["6-------..4-----", "7--.5-..6--.5---", "7--.54-.6--.5.4-"],
        )
        .at(-1.0, -0.2),
        layer(Bed, Voice::Pad, Role::Held, choir(4, 57, 81), NONE),
        layer(
            Bass,
            Voice::RoundBass,
            Role::Low,
            choir(1, 33, 48),
            ["7---------------", "8-----6-7-----6-", "8--.7-6-8---f-6a"],
        )
        .when(0.33, 1.0),
        layer(
            Tune,
            Voice::Bell,
            Role::Tune(&[
                "7-5-6-..7---....5-6-7-----......",
                "6---..7-6-5-....5---..6-5-......",
            ]),
            choir(1, 72, 88),
            NONE,
        )
        .when(0.76, 1.0),
    ],
    fill: Some((Drum::Clap, "........4...5.66")),
    big: 0.15,
    room: Room {
        secs: 1.3,
        size: 0.8,
        dark: 0.3,
        before: 0.012,
        low_cut: 280.0,
    },
    echo_beats: 0.75,
    mix: [
        strip(-6.0, 0.0, 0.08, 0.0, DRUM_CUT),
        strip(-7.5, 0.4, 0.0, 0.0, BASS_CUT).wide(0.0),
        strip(-6.5, 0.12, 0.2, 0.14, KEYS_CUT),
        strip(-15.0, 0.4, 0.3, 0.0, BED_CUT).wide(1.3),
        strip(-11.5, 0.0, 0.3, 0.25, TUNE_CUT),
        strip(-20.0, 0.0, 0.5, 0.0, AIR_CUT),
    ],
    dark: 0.2,
};

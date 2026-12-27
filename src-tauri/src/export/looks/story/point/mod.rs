mod boxed;
mod drawn;
mod lifted;

use super::gear::{look, Gear, Shares};

pub const LOOKS: &[Gear] = &[
    look("circle", drawn::circle)
        .time(3.5, 1.2, 2.8)
        .fx("drawn"),
    look("arrow", drawn::arrow).time(3.5, 1.2, 2.8).fx("drawn"),
    look("highlighter", drawn::highlighter)
        .time(4.8, 2.8, 4.1)
        .fx("highlighter"),
    look("magnifier", boxed::magnifier)
        .time(4.0, 1.0, 3.0)
        .fx("magnifier"),
    look("stage-light", boxed::stage_light)
        .time(4.0, 1.0, 3.0)
        .fx("stage-light")
        .shares(Shares::Pass),
    look("neon", boxed::neon)
        .time(4.5, 1.9, 3.8)
        .fx("neon")
        .shares(Shares::Rest),
    look("target", boxed::target)
        .time(4.5, 1.7, 3.8)
        .fx("target")
        .shares(Shares::Rest),
    look("fire", boxed::fire)
        .time(4.5, 1.1, 3.6)
        .fx("fire")
        .shares(Shares::Rest),
    look("x-ray", boxed::x_ray).time(4.5, 1.9, 2.7).fx("x-ray"),
    look("colour-pop", boxed::colour_pop)
        .time(4.5, 1.6, 3.1)
        .fx("colour-pop")
        .shares(Shares::Pass),
    look("hologram", lifted::hologram)
        .time(4.5, 1.2, 3.5)
        .fx("hologram")
        .shares(Shares::Rest),
    look("sticker", lifted::sticker)
        .time(4.5, 1.7, 3.2)
        .fx("sticker")
        .shares(Shares::Rest),
];

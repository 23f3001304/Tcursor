use super::dust::{dust, end, Dust};
use super::{Hit, Kit};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::ring::{ring, Drop};
use crate::sound::SR;

pub fn kick(h: &Hit) -> Stereo {
    let mut c = h.chance("kick");
    // How far the pitch begins above its rest, how fast it sinks, how long it stands, the beater, the drive.
    let (over, sink, fall, beater, top, drive) = match h.kit {
        Kit::Round => (150.0, 0.021, 0.15, 0.2, 3_200.0, 1.5),
        Kit::House => (215.0, 0.019, 0.17, 0.34, 6_000.0, 2.0),
        Kit::Dusty => (95.0, 0.026, 0.13, 0.22, 1_900.0, 2.1),
        Kit::Big => (90.0, 0.034, 0.32, 0.26, 2_300.0, 2.0),
        Kit::Light => (170.0, 0.016, 0.1, 0.22, 4_600.0, 1.4),
    };
    let secs = fall * 5.5;
    let drop = Drop {
        from: h.tune + over,
        to: h.tune,
        sink,
        rise: 0.0008,
        fall,
        drive,
    };
    let mut x = drop.play((secs * SR) as usize);
    let hard = beater * (0.3 + 0.7 * h.loud);
    for (loud, from, to, fall) in [
        (hard, 700.0, top, 0.0035),
        (hard * 0.8, 120.0, 900.0, 0.011),
    ] {
        dust(
            &mut x,
            &mut c,
            &Dust {
                loud,
                from,
                to,
                fall,
                at: 0.0,
            },
        );
    }
    end(&mut x, 0.02);
    Stereo::from_mono(&x, 0.0)
}

pub fn tom(h: &Hit) -> Stereo {
    let mut c = h.chance("tom");
    let to = [98.0, 123.0, 82.0, 147.0][h.take as usize % 4];
    let mut x = Drop {
        from: to * 1.5,
        to,
        sink: 0.035,
        rise: 0.001,
        fall: 0.16,
        drive: 1.4,
    }
    .play((0.9 * SR) as usize);
    dust(
        &mut x,
        &mut c,
        &Dust {
            loud: 0.34,
            from: 300.0,
            to: 2_600.0,
            fall: 0.014,
            at: 0.0,
        },
    );
    end(&mut x, 0.05);
    Stereo::from_mono(&x, [-0.3, 0.1, 0.35, -0.1][h.take as usize % 4])
}

// A very large drum in a hall, for the first beat of something important.
pub fn low(h: &Hit) -> Stereo {
    let mut c = h.chance("low");
    let mut x = Drop {
        from: h.tune * 2.1,
        to: h.tune,
        sink: 0.045,
        rise: 0.002,
        fall: 0.36,
        drive: 2.0,
    }
    .play((2.0 * SR) as usize);
    ring(&mut x, h.tune * 1.593, 0.24, 0.19);
    ring(&mut x, h.tune * 2.295, 0.13, 0.13);
    dust(
        &mut x,
        &mut c,
        &Dust {
            loud: 0.5,
            from: 90.0,
            to: 1_500.0,
            fall: 0.032,
            at: 0.0,
        },
    );
    end(&mut x, 0.1);
    Stereo::from_mono(&x, 0.0)
}

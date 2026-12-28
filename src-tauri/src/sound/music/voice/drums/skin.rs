use super::dust::{dust, wide, Dust};
use super::{Hit, Kit};
use crate::sound::dsp::filter::Shape;
use crate::sound::dsp::level::press::soft;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::ring::ring;
use crate::sound::SR;

pub fn snare(h: &Hit) -> Stereo {
    let mut c = h.chance("snare");
    let (body, tone, wires, top, fall) = match h.kit {
        Kit::Dusty => (178.0, 0.36, 0.95, 6_200.0, 0.095),
        Kit::Big => (152.0, 0.42, 1.0, 6_800.0, 0.17),
        _ => (192.0, 0.32, 1.0, 9_500.0, 0.11),
    };
    let own = body * c.within(0.985, 1.015);
    let mut x = vec![0.0; (0.4 * SR) as usize];
    ring(&mut x, own, tone, 0.055);
    ring(&mut x, own * 1.78, tone * 0.5, 0.036);
    ring(&mut x, own * 2.6, tone * 0.16, 0.02);
    let hard = 0.55 + 0.45 * h.loud;
    let all = [
        Dust {
            loud: wires * hard,
            from: 1_500.0,
            to: top,
            fall,
            at: 0.0,
        },
        Dust {
            loud: 0.5 * hard,
            from: 700.0,
            to: 4_200.0,
            fall: 0.009,
            at: 0.0,
        },
    ];
    let mut out = wide(0.7, &x, &mut c, &all);
    out.each(|v| soft(v * 1.3) * 0.85);
    out
}

// Several hands that never quite meet.
pub fn clap(h: &Hit) -> Stereo {
    let mut c = h.chance("clap");
    let (lo, hi) = if h.kit == Kit::Light {
        (1_100.0, 6_500.0)
    } else {
        (850.0, 5_200.0)
    };
    let mut all: Vec<Dust> = [0.0, 0.0105, 0.021]
        .iter()
        .map(|at| Dust {
            loud: 0.75,
            from: lo,
            to: hi,
            fall: 0.0045,
            at: at + c.within(0.0, 0.002),
        })
        .collect();
    all.push(Dust {
        loud: 0.62,
        from: lo,
        to: hi,
        fall: 0.085,
        at: 0.031,
    });
    let mut out = wide(0.6, &[], &mut c, &all);
    out.tint(&[Shape::Bell {
        hz: 1_350.0,
        q: 1.1,
        db: 5.0,
    }]);
    out
}

pub fn rim(h: &Hit) -> Stereo {
    let mut c = h.chance("rim");
    let k = c.within(0.985, 1.015);
    let mut x = vec![0.0; (0.14 * SR) as usize];
    for (hz, loud, secs) in [
        (478.0, 0.5, 0.015),
        (1_720.0, 0.42, 0.011),
        (2_610.0, 0.16, 0.006),
    ] {
        ring(&mut x, hz * k, loud, secs);
    }
    dust(
        &mut x,
        &mut c,
        &Dust {
            loud: 0.3,
            from: 1_500.0,
            to: 7_000.0,
            fall: 0.002,
            at: 0.0,
        },
    );
    Stereo::from_mono(&x, 0.0)
}

pub fn snap(h: &Hit) -> Stereo {
    let mut c = h.chance("snap");
    let mut x = vec![0.0; (0.1 * SR) as usize];
    ring(&mut x, 2_050.0 * c.within(0.96, 1.04), 0.34, 0.006);
    let all = [
        Dust {
            loud: 0.5,
            from: 1_500.0,
            to: 5_200.0,
            fall: 0.003,
            at: 0.0,
        },
        Dust {
            loud: 0.7,
            from: 1_300.0,
            to: 5_800.0,
            fall: 0.013,
            at: 0.0075,
        },
    ];
    wide(0.25, &x, &mut c, &all)
}

pub fn brush(h: &Hit) -> Stereo {
    let mut c = h.chance("brush");
    let all = [
        Dust {
            loud: 0.36,
            from: 1_900.0,
            to: 7_500.0,
            fall: 0.07,
            at: 0.0,
        },
        Dust {
            loud: 0.3,
            from: 500.0,
            to: 2_600.0,
            fall: 0.02,
            at: 0.0,
        },
    ];
    wide(0.4, &[], &mut c, &all)
}

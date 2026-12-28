use super::*;

fn region(kind: EffectKind, rect: Option<[f32; 4]>) -> EffectRegion {
    EffectRegion {
        id: "p0".into(),
        kind,
        start_ms: 1000,
        end_ms: 3000,
        fade_in_ms: 200,
        fade_out_ms: 400,
        mode: None,
        dim: None,
        radius: None,
        feather: None,
        layer: 0,
        rect,
        strength: None,
        roundness: None,
        object: None,
    }
}

#[test]
fn strength_is_full_inside_the_region_and_ramps_outside_it() {
    let e = region(EffectKind::Blur, Some([0.1, 0.1, 0.2, 0.2]));
    for (t, want) in [
        (0u32, 0.0f32),
        (799, 0.0),
        (800, 0.0),
        (900, 0.5),
        (1000, 1.0),
        (2000, 1.0),
        (2999, 1.0),
        (3000, 1.0),
        (3200, 0.5),
        (3400, 0.0),
        (9000, 0.0),
    ] {
        assert!(
            (strength_at(&e, t) - want).abs() < 1e-4,
            "t {t}: want {want}, got {}",
            strength_at(&e, t)
        );
    }
}

#[test]
fn zero_length_fades_cut_hard_at_the_region_bounds() {
    let mut e = region(EffectKind::Pixelate, Some([0.1, 0.1, 0.2, 0.2]));
    e.fade_in_ms = 0;
    e.fade_out_ms = 0;
    for (t, want) in [(999u32, 0.0f32), (1000, 1.0), (2999, 1.0), (3000, 0.0)] {
        assert_eq!(strength_at(&e, t), want, "t {t}");
    }
}

#[test]
fn privacy_at_takes_blur_and_pixelate_in_source_pixels_and_layer_order() {
    let mut b = region(EffectKind::Blur, Some([0.1, 0.2, 0.3, 0.4]));
    b.layer = 1;
    let mut p = region(EffectKind::Pixelate, Some([0.5, 0.5, 0.25, 0.25]));
    p.id = "p1".into();
    let others = [
        region(EffectKind::Spotlight, Some([0.1, 0.1, 0.2, 0.2])),
        region(EffectKind::Highlight, Some([0.1, 0.1, 0.2, 0.2])),
        region(EffectKind::Blur, None),
    ];
    let mut all = vec![b, p];
    all.extend(others);
    let got = privacy_at(&all, 1920, 1080, 2000);
    assert_eq!(
        got.len(),
        2,
        "spotlight, highlight and a rectless blur are not privacy masks"
    );
    let (pix, bl) = (got[0], got[1]);
    assert!(pix.pixelate && !bl.pixelate, "layer 0 before layer 1");
    let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
    assert!(close(bl.mn[0], 192.0) && close(bl.mn[1], 216.0));
    assert!(close(bl.mx[0], 768.0) && close(bl.mx[1], 648.0));
    assert!(
        close(bl.amount_px, 21.6),
        "DEFAULT_BLUR of the recording's height"
    );
    assert!(
        close(bl.feather_px, 10.8),
        "DEFAULT_MASK_FEATHER of the recording's height"
    );
    assert!(
        close(bl.r, 25.92),
        "roundness 0.06 of the short side, 432 px"
    );
    assert!(
        close(pix.amount_px, 19.44),
        "DEFAULT_PIXEL of the recording's height"
    );
    assert!(close(pix.mn[0], 960.0) && close(pix.mx[1], 810.0));
}

#[test]
fn the_ramp_grows_the_blur_radius_and_the_pixel_size() {
    let b = region(EffectKind::Blur, Some([0.1, 0.1, 0.2, 0.2]));
    let mut p = region(EffectKind::Pixelate, Some([0.5, 0.5, 0.2, 0.2]));
    p.id = "p1".into();
    let got = privacy_at(&[b, p], 1920, 1080, 900);
    assert_eq!(got.len(), 2);
    assert!((got[0].amount_px - 10.8).abs() < 1e-3, "half of 21.6 px");
    assert!(
        (got[1].amount_px - 10.22).abs() < 1e-3,
        "half way from 1 px cells to 19.44 px cells"
    );
    assert!(
        privacy_at(
            &[region(EffectKind::Blur, Some([0.1, 0.1, 0.2, 0.2]))],
            1920,
            1080,
            700
        )
        .is_empty(),
        "no mask before the ramp starts"
    );
}

#[test]
fn an_edge_on_the_frame_border_is_pushed_past_it() {
    let got = privacy_at(
        &[region(EffectKind::Blur, Some([0.0, 0.0, 0.2, 0.2]))],
        1920,
        1080,
        2000,
    );
    let m = got[0];
    assert!(
        (m.r - 12.96).abs() < 1e-3,
        "roundness of the 216 px short side"
    );
    let past = m.r + m.feather_px;
    assert!(
        m.mn[0] <= -past && m.mn[1] <= -past,
        "the corner rounding and the soft edge land outside the frame: {:?}",
        m.mn
    );
    assert!((m.mx[0] - 384.0).abs() < 1e-3 && (m.mx[1] - 216.0).abs() < 1e-3);
}

#[test]
fn a_rect_hanging_off_the_frame_reaches_past_it() {
    let got = privacy_at(
        &[region(EffectKind::Blur, Some([0.9, 0.9, 0.3, 0.3]))],
        1920,
        1080,
        2000,
    );
    assert_eq!(got.len(), 1);
    let (m, past) = (got[0], got[0].r + got[0].feather_px);
    assert!(
        m.mx[0] >= 1920.0 + past && m.mx[1] >= 1080.0 + past,
        "{:?}",
        m.mx
    );
    assert!((m.mn[0] - 1728.0).abs() < 1e-3 && (m.mn[1] - 972.0).abs() < 1e-3);
}

#[test]
fn a_strength_outside_the_ops_range_is_clamped_on_the_way_in() {
    let mut e = region(EffectKind::Blur, Some([0.1, 0.1, 0.2, 0.2]));
    e.strength = Some(1e16);
    let got = privacy_at(std::slice::from_ref(&e), 1920, 1080, 2000);
    assert!(
        (got[0].amount_px - 129.6).abs() < 1e-2,
        "0.12 of 1080 px, got {}",
        got[0].amount_px
    );
    e.strength = Some(-3.0);
    let got = privacy_at(&[e], 1920, 1080, 2000);
    assert!(
        (got[0].amount_px - 2.16).abs() < 1e-3,
        "0.002 of 1080 px, got {}",
        got[0].amount_px
    );
}

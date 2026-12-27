use super::*;
use crate::export::cursor::pack::packlist::list_packs;
use std::io::Write;
use std::path::PathBuf;

const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn temp_pack_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("tcursor_pack_test").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn busy_resolves_to_arrow_bytes_and_hotspot_for_the_builtin_pack() {
    let rows = sprite_sources(DEFAULT_PACK_ID);
    let (_, arrow_bytes, arrow_hot) = rows.iter().find(|(k, ..)| *k == CursorType::Arrow).unwrap();
    let (_, busy_bytes, busy_hot) = rows.iter().find(|(k, ..)| *k == CursorType::Busy).unwrap();
    assert_eq!(busy_bytes, arrow_bytes);
    assert_eq!(busy_hot, arrow_hot);
    let builtin_busy = SPRITES
        .iter()
        .find(|&&(k, ..)| k == CursorType::Busy)
        .unwrap();
    assert_ne!(busy_bytes.as_slice(), builtin_busy.1);
}

#[test]
fn busy_resolves_to_arrow_even_when_a_custom_pack_overrides_arrow() {
    let dir = temp_pack_dir("busy_follows_custom_arrow");
    std::fs::write(dir.join("arrow.png"), TINY_PNG).unwrap();
    let rows = sprite_sources_from_dir(&dir);
    let (_, raw_busy_bytes, _) = rows.iter().find(|(k, ..)| *k == CursorType::Busy).unwrap();
    let builtin_busy = SPRITES
        .iter()
        .find(|&&(k, ..)| k == CursorType::Busy)
        .unwrap();
    assert_eq!(raw_busy_bytes.as_slice(), builtin_busy.1);

    let mut fixed = rows;
    busy_as_arrow(&mut fixed);
    let (_, busy_bytes, _) = fixed.iter().find(|(k, ..)| *k == CursorType::Busy).unwrap();
    assert_eq!(busy_bytes.as_slice(), TINY_PNG);
}

#[test]
fn empty_pack_id_also_resolves_to_builtin() {
    assert_eq!(sprite_sources("").len(), SPRITES.len());
}

#[test]
fn nonexistent_pack_folder_falls_back_to_builtin_for_every_kind() {
    let rows = sprite_sources_from_dir(Path::new("C:/tcursor_pack_that_does_not_exist"));
    assert_eq!(rows.len(), SPRITES.len());
    for (kind, bytes, hot) in &rows {
        let builtin = SPRITES.iter().find(|&&(k, ..)| k == *kind).unwrap();
        assert_eq!(bytes.as_slice(), builtin.1);
        assert_eq!(*hot, builtin.2);
    }
}

#[test]
fn custom_png_overrides_one_kind_others_fall_back_to_builtin() {
    let dir = temp_pack_dir("override_one");
    std::fs::write(dir.join("arrow.png"), TINY_PNG).unwrap();
    let mut hs = std::fs::File::create(dir.join("hotspots.json")).unwrap();
    hs.write_all(br#"{"arrow": [0.1, 0.2]}"#).unwrap();

    let rows = sprite_sources_from_dir(&dir);
    let (_, arrow_bytes, arrow_hot) = rows.iter().find(|(k, ..)| *k == CursorType::Arrow).unwrap();
    assert_eq!(arrow_bytes.as_slice(), TINY_PNG);
    assert_eq!(*arrow_hot, (0.1, 0.2));

    let (_, hand_bytes, hand_hot) = rows.iter().find(|(k, ..)| *k == CursorType::Hand).unwrap();
    let builtin_hand = SPRITES
        .iter()
        .find(|&&(k, ..)| k == CursorType::Hand)
        .unwrap();
    assert_eq!(hand_bytes.as_slice(), builtin_hand.1);
    assert_eq!(*hand_hot, builtin_hand.2);
}

#[test]
fn missing_hotspot_entry_for_a_provided_kind_defaults_to_center() {
    let dir = temp_pack_dir("no_hotspot_entry");
    std::fs::write(dir.join("arrow.png"), TINY_PNG).unwrap();
    let rows = sprite_sources_from_dir(&dir);
    let (_, _, hot) = rows.iter().find(|(k, ..)| *k == CursorType::Arrow).unwrap();
    assert_eq!(*hot, (0.5, 0.5));
}

#[test]
fn empty_png_file_is_treated_as_absent_and_falls_back() {
    let dir = temp_pack_dir("empty_png");
    std::fs::write(dir.join("arrow.png"), []).unwrap();
    let rows = sprite_sources_from_dir(&dir);
    let (_, bytes, _) = rows.iter().find(|(k, ..)| *k == CursorType::Arrow).unwrap();
    let builtin_arrow = SPRITES
        .iter()
        .find(|&&(k, ..)| k == CursorType::Arrow)
        .unwrap();
    assert_eq!(bytes.as_slice(), builtin_arrow.1);
}

#[test]
fn kind_filename_matches_serde_name_plus_png() {
    assert_eq!(kind_filename(CursorType::Arrow), "arrow.png");
    assert_eq!(kind_filename(CursorType::ResizeNs), "resize_ns.png");
}

#[test]
fn kind_name_round_trips_every_variant_through_serde() {
    for &(kind, ..) in SPRITES {
        let name = kind_name(kind);
        assert!(!name.is_empty());
        assert_eq!(kind_filename(kind), format!("{name}.png"));
    }
}

#[test]
fn a_v2_pack_declares_its_busy_animation_and_keeps_its_own_busy_sprite() {
    use crate::export::cursor::draw::busy::BusyAnim;
    let spec = busy_spec("cat").expect("the Cat pack declares a busy animation");
    assert_eq!((spec.anim, spec.frames), (BusyAnim::Spin, 30));
    let frames = busy_frames("cat");
    assert_eq!(frames.len(), 30);
    let busy = sprite_sources("cat")
        .into_iter()
        .find(|r| r.0 == CursorType::Busy);
    assert!(frames
        .iter()
        .all(|f| Some(f.1) == busy.as_ref().map(|b| b.2)));
    let rows = sprite_sources("cat");
    let (_, arrow, _) = rows.iter().find(|(k, ..)| *k == CursorType::Arrow).unwrap();
    let (_, busy, _) = rows.iter().find(|(k, ..)| *k == CursorType::Busy).unwrap();
    assert_ne!(busy, arrow, "an animated busy state keeps its own sprite");
}

#[test]
fn the_embedded_pack_and_a_v1_pack_declare_no_busy_animation() {
    for id in [DEFAULT_PACK_ID, "", "tcursor_pack_that_does_not_exist"] {
        assert!(busy_spec(id).is_none(), "{id}");
        assert!(busy_frames(id).is_empty(), "{id}");
    }
}

#[test]
fn every_shipped_pack_declares_a_usable_busy_animation() {
    for info in list_packs(None)
        .iter()
        .filter(|p| p.builtin && p.id != DEFAULT_PACK_ID)
    {
        let spec = busy_spec(&info.id).unwrap_or_else(|| panic!("{} declares no busy", info.id));
        assert!(spec.fps > 0.0, "{} has fps {}", info.id, spec.fps);
        let rows = sprite_sources(&info.id);
        assert_eq!(rows.len(), SPRITES.len(), "{}", info.id);
        assert!(rows.iter().all(|(_, b, _)| !b.is_empty()), "{}", info.id);
        let frames = busy_frames(&info.id);
        let seen: std::collections::HashSet<_> = frames.iter().map(|f| &f.0).collect();
        assert!(seen.len() >= 12, "{} hardly moves: {}", info.id, seen.len());
    }
}

#[test]
fn exactly_one_shipped_pack_is_a_lens_and_the_default_is_never_one() {
    assert_eq!(material(DEFAULT_PACK_ID), None);
    assert!(!is_glass(DEFAULT_PACK_ID) && !is_glass("") && !is_glass("no_such_pack"));
    let shipped = list_packs(None);
    let glass: Vec<&str> = shipped
        .iter()
        .filter(|p| is_glass(&p.id))
        .map(|p| p.id.as_str())
        .collect();
    assert_eq!(
        glass.len(),
        1,
        "exactly one shipped pack declares material: glass, got {glass:?}"
    );
    assert_eq!(
        shipped
            .iter()
            .find(|p| is_glass(&p.id))
            .map(|p| p.category.as_str()),
        Some("Glass and glow"),
        "and it is listed in the glass section"
    );
    for p in &shipped {
        assert_eq!(
            p.material,
            material(&p.id),
            "{} on the wire vs on disk",
            p.id
        );
    }
}

// THE EXPORT MUST NOT CHANGE. The embedded pack having a real folder on disk is a GRID
// concern: `sprite_sources("default")` still returns `cursorset::SPRITES` verbatim (busy
// remapped to arrow), never the folder's files. Pinned two ways - the bytes, and one actually
// drawn frame, so a future "just resolve default through its folder" refactor cannot slip past.
#[test]
fn the_default_pack_still_exports_from_the_embedded_sprites_not_its_folder() {
    use crate::export::cursor::draw::sprite::{decode_sprite, CursorSprite};
    use crate::export::cursor::draw::stamp::{Canvas, Stamp};

    let rows = sprite_sources(DEFAULT_PACK_ID);
    let arrow = SPRITES
        .iter()
        .find(|&&(k, ..)| k == CursorType::Arrow)
        .unwrap();
    for ((kind, bytes, hot), &(sk, spng, shot)) in rows.iter().zip(SPRITES.iter()) {
        assert_eq!(*kind, sk);
        let (want_png, want_hot) = if sk == CursorType::Busy {
            (arrow.1, arrow.2)
        } else {
            (spng, shot)
        };
        assert_eq!(
            bytes.as_slice(),
            want_png,
            "{sk:?} bytes came from somewhere else"
        );
        assert_eq!(*hot, want_hot, "{sk:?} hotspot");
    }

    let (_, png, hot) = rows.iter().find(|(k, ..)| *k == CursorType::Arrow).unwrap();
    let Some(spr) = decode_sprite(png, *hot) else {
        return;
    };
    let on_a_frame = |spr: &CursorSprite| {
        let mut px = vec![0u8; 64 * 64 * 4];
        let whole = Stamp {
            at: (32.0, 32.0),
            scale: (0.12, 0.12),
            angle_deg: 0.0,
            alpha: 1.0,
        };
        let mut canvas = Canvas::new(64, 64);
        canvas.stamp(spr, whole, (0, 0, 64, 64));
        canvas.paint(&mut px);
        px
    };
    let drawn = on_a_frame(&spr);
    let reference = on_a_frame(&decode_sprite(arrow.1, arrow.2).unwrap());
    assert_eq!(
        drawn, reference,
        "a drawn Default frame must be byte-identical to the embedded one"
    );
    assert!(
        drawn.iter().any(|&b| b != 0),
        "the frame actually drew something"
    );
}

#[test]
fn only_the_embedded_default_set_inverts_for_a_dark_theme() {
    assert!(theme_inverts(DEFAULT_PACK_ID));
    for id in ["cartoon", "gradient-glass", "neon", "my-imported-pack"] {
        assert!(!theme_inverts(id), "{id} is artwork with its own colours");
    }
}

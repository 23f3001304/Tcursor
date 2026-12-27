use super::*;
use wgpu::naga;

pub(crate) fn sound(name: &str, source: &str) -> Result<(), String> {
    let module = naga::front::wgsl::parse_str(source)
        .map_err(|e| format!("{name}: {}", e.emit_to_string(source)))?;
    let (flags, caps) = (
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    naga::valid::Validator::new(flags, caps)
        .validate(&module)
        .map(|_| ())
        .map_err(|e| format!("{name}: {}", e.emit_to_string(source)))
}

#[test]
fn every_shader_is_sound() {
    let own = [("scene", SCENE), ("sea", SEA)];
    let mut all: Vec<(String, String)> = own
        .iter()
        .map(|(n, s)| (n.to_string(), format!("{COMMON}{s}")))
        .collect();
    all.push(("onto".into(), format!("{COMMON}{ONTO}")));
    all.push(("ink".into(), ink_source(None)));
    all.push(("copy".into(), COPY.into()));
    all.push(("down".into(), DOWN.into()));
    all.extend(
        fx().keys()
            .map(|k| (format!("fx {k}"), fx_source(k, None).unwrap())),
    );
    all.extend(
        shapes()
            .keys()
            .map(|k| (format!("shape {k}"), mesh_source(k, None).unwrap())),
    );
    all.extend(
        sprites()
            .keys()
            .map(|k| (format!("dabs {k}"), dabs_source(k).unwrap())),
    );
    assert!(all.len() > 110, "only {} shaders found", all.len());
    let bad: Vec<String> = all.iter().filter_map(|(n, s)| sound(n, s).err()).collect();
    assert!(
        bad.is_empty(),
        "{} do not hold:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn only_looks_that_draw_the_window_themselves_ask_for_it() {
    for name in ["lift", "magnifier", "sticker", "hologram", "ambient"] {
        assert!(reads_window(name), "{name}");
    }
    for name in ["plain", "water", "sunlight", "aurora", "nothing"] {
        assert!(!reads_window(name), "{name}");
    }
}

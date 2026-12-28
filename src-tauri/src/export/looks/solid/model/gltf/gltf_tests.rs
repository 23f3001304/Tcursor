use super::super::super::{picture, Eye, Scene};
use super::super::tests::{open, small_png, still, Made};
use super::super::{read, Picture, PARTS};
use serde_json::json;

#[test]
fn what_cannot_be_read_is_said_in_one_sentence() {
    let said = |bytes: &[u8], name: &str, word: &str| {
        let e = open(bytes, name).unwrap_err();
        assert!(
            e.contains(word) && e.ends_with('.') && !e.contains('\n'),
            "{e}"
        );
    };
    for (key, word) in [
        ("KHR_draco_mesh_compression", "Draco"),
        ("EXT_meshopt_compression", "meshopt"),
        ("KHR_texture_basisu", "KTX2"),
        ("ACME_new\nthing", "ACME_newthing"),
    ] {
        let mut m = Made::new();
        m.json["extensionsRequired"] = json!([key]);
        said(&m.glb(), "a.glb", word);
    }
    said(
        b"{\"buffers\":[{\"uri\":\"far.bin\"}]}",
        "a.gltf",
        "far.bin",
    );
    said(b"{}", "a.gltf", "nothing");
    said(b"glTF\x01\0\0\0", "a.glb", "2.0");
    said(b"glTF\x02\0\0\0\x0c\0\0\0", "a.glb", "broken");
    said(b"v 1 2 3", "a.obj", "nothing");
    said(b"Kaydara", "a.FBX", ".glb");
    said(b"hello", "a.txt", "3D file");
}

#[test]
fn only_files_next_to_it_are_asked_for() {
    for name in [
        "../a.bin",
        "/etc/a",
        "C:/a.bin",
        "x/../../a",
        "%2e%2e/a",
        "..\\a",
        "http://a/b",
        "",
    ] {
        let text = json!({"buffers": [{"uri": name}]}).to_string();
        let more = |n: &str| panic!("it asked for {n}");
        assert!(read(text.as_bytes(), "a.gltf", &more, &|_| None).is_err());
        let text = format!("mtllib {name}\nv 0 0 0\n");
        assert!(read(text.as_bytes(), "a.obj", &more, &|_| None).is_err());
    }
}

#[test]
fn parts_that_hang_on_themselves_are_taken_once() {
    let mut m = Made::new();
    m.json["nodes"][1]["children"] = json!([0, 1, 7]);
    assert_eq!(m.model().parts.len(), 2);
}

#[test]
fn a_file_that_asks_for_too_much_is_refused() {
    let mut m = Made::new();
    m.json["accessors"][0] = json!({"count": u64::MAX, "type": "VEC3", "componentType": 5126});
    assert!(open(&m.glb(), "a.glb").is_err());
    m.json["accessors"][0]["count"] = 19_000_000.into();
    assert!(open(&m.glb(), "a.glb").is_err());
    let mut m = Made::new();
    let node = json!({"mesh": 0});
    m.json["nodes"] = vec![node; PARTS + 1].into();
    assert!(open(&m.glb(), "a.glb").unwrap_err().contains("too many"));
    let deep = "[".repeat(100_000);
    assert!(open(deep.as_bytes(), "a.gltf").is_err());
}

// The program that makes 3D models from pictures writes them like this.
#[test]
fn a_model_whose_pictures_are_webp_keeps_them() {
    let mut m = Made::new();
    m.json["extensionsRequired"] = json!(["EXT_texture_webp"]);
    m.json["textures"] = json!([{"extensions": {"EXT_texture_webp": {"source": 0}}}]);
    m.json["images"] = json!([{"uri": "a.webp"}]);
    m.json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({"index": 0});
    let near = |_: &str| Some(b"RIFF".to_vec());
    let made = |b: &[u8]| Picture::new([1, 1], vec![b[0], 9, 9, 255]);
    let model = read(&m.glb(), "a.glb", &near, &made).unwrap();
    let skin = &model.things(None, 0.0, &still)[0].skin;
    assert_eq!(skin.picture.as_ref().unwrap().data[0], b'R');
}

// INVARIANT: whatever is in a file, reading and drawing it never stops the program.
#[test]
fn no_broken_file_stops_the_program() {
    let mut m = Made::new();
    m.clip("rotation", "CUBICSPLINE", &[0.0, 1.0], &[0.3; 24]);
    let which = m.add("VEC4", &[0.0, 1.0, 9.0, 3.0].repeat(4));
    m.json["meshes"][0]["primitives"][0]["attributes"]["JOINTS_0"] = which.into();
    m.json["meshes"][0]["primitives"][0]["attributes"]["WEIGHTS_0"] = which.into();
    m.json["skins"] = json!([{"joints": [0, 1], "inverseBindMatrices": 0}]);
    m.json["nodes"][1]["skin"] = 0.into();
    let png = small_png([9; 4]);
    m.json["images"] = json!([{"bufferView": m.json["bufferViews"].as_array().unwrap().len()}]);
    let view = json!({"buffer": 0, "byteOffset": m.data.len(), "byteLength": png.len()});
    m.json["bufferViews"].as_array_mut().unwrap().push(view);
    m.data.extend(png);
    m.json["textures"] = json!([{"source": 0}]);
    m.json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({"index": 0});
    let obj = b"o a\nv 0 0 0\nv 1 0 0\nv 0 1 0\nvn 0 0 1\nvt 1 1\nusemtl b\nf 1/1/1 2/1/1 3/1/1\nf -1 -2 -3\n";
    let mut seed = 11u32;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as usize % n.max(1)
    };
    let mut good = 0;
    for (name, whole, times) in [("a.glb", m.glb(), 6000), ("a.obj", obj.to_vec(), 3000)] {
        for n in 0..times {
            let mut b = whole.clone();
            for _ in 0..next(4) + 1 {
                let i = next(b.len());
                match n % 3 {
                    0 => b.truncate(i),
                    1 => b[i..].iter_mut().take(1).for_each(|v| *v = next(256) as u8),
                    // A digit for another one keeps the text sound and makes its numbers wrong.
                    _ => {
                        let digit = b.iter().skip(i).position(u8::is_ascii_digit);
                        digit
                            .into_iter()
                            .for_each(|d| b[i + d] = b'0' + next(10) as u8);
                    }
                }
            }
            if let Ok(m) = open(&b, name) {
                good += 1;
                assert!(m
                    .things(Some(0), 0.4, &still)
                    .iter()
                    .all(|t| t.mesh.sound()));
                if good % 40 == 0 {
                    let things = m.things(Some(0), 0.4, &still);
                    let near = Eye {
                        at: things[0].place.put([0.0; 3]),
                        ..Eye::default()
                    };
                    picture(
                        &Scene {
                            things,
                            eye: near,
                            ..Scene::default()
                        },
                        24,
                        24,
                    );
                }
                let _ = m.fitted();
            }
        }
    }
    assert!(good > 1000, "{good}");
}

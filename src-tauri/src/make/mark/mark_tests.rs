use super::{glb, png, SOURCE};
use crate::make::clean::Pixels;
use crate::make::fake::triangle;
use flate2::Crc;

fn blocks(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let (mut out, mut at) = (Vec::new(), 8);
    while at < bytes.len() {
        let len = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        let mut sum = Crc::new();
        sum.update(&bytes[at + 4..at + 8 + len]);
        let kept = u32::from_be_bytes(bytes[at + 8 + len..at + 12 + len].try_into().unwrap());
        assert_eq!(sum.sum(), kept);
        let name = String::from_utf8(bytes[at + 4..at + 8].to_vec()).unwrap();
        out.push((name, bytes[at + 8..at + 8 + len].to_vec()));
        at += 12 + len;
    }
    out
}

#[test]
fn a_picture_says_that_a_model_made_it_and_is_the_same_otherwise() {
    let p = Pixels::new(9, 5, |x, y| [x as u8 * 20, y as u8 * 40, 7, 255 - x as u8]);
    let out = png(&p.png(), "Fake & <Co> \u{e4}").unwrap();
    assert_eq!(Pixels::read(&out).unwrap(), p);
    let all = blocks(&out);
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names[..3], ["IHDR", "tEXt", "iTXt"]);
    let words = String::from_utf8(all[1].1.clone()).unwrap();
    assert!(
        words.starts_with("Source\0Made by an AI model (Fake & <Co> )"),
        "{words}"
    );
    let xmp = String::from_utf8(all[2].1.clone()).unwrap();
    assert!(xmp.starts_with("XML:com.adobe.xmp\0\0\0\0\0<?xpacket"));
    assert!(xmp.contains(&format!("Iptc4xmpExt:DigitalSourceType=\"{SOURCE}\"")));
    assert!(xmp.contains("Fake &amp; &lt;Co&gt; \u{e4}"));
    assert_eq!(png(b"no picture", "x"), None);
}

#[test]
fn a_model_says_so_too_and_can_still_be_read() {
    let out = glb(&triangle(), "Fake").unwrap();
    assert_eq!(out.len() % 4, 0);
    let long = |at: usize| u32::from_le_bytes(out[at..at + 4].try_into().unwrap()) as usize;
    assert_eq!(long(8), out.len());
    let text: serde_json::Value = serde_json::from_slice(&out[20..20 + long(12)]).unwrap();
    assert_eq!(text["asset"]["version"], "2.0");
    assert_eq!(text["asset"]["extras"]["digitalSourceType"], SOURCE);
    assert_eq!(text["asset"]["extras"]["madeBy"], "Fake");
    let read = crate::export::looks::solid::model::read(&out, "a.glb", &|_| None, &|_| None);
    assert!(read.is_ok());
    assert_eq!(glb(b"glTF", "x"), None);
}

use super::{SOURCE, TOOL};
use flate2::Crc;

const START: &[u8] = b"\x89PNG\r\n\x1a\n";
// The first block of every PNG, with its length, name and sum.
const HEAD: usize = START.len() + 25;

fn block(name: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut sum = Crc::new();
    sum.update(name);
    sum.update(body);
    let len = (body.len() as u32).to_be_bytes();
    [&len[..], name, body, &sum.sum().to_be_bytes()].concat()
}

fn escaped(s: &str) -> String {
    let s = s.replace('&', "&amp;").replace('<', "&lt;");
    s.replace('>', "&gt;").replace('"', "&quot;")
}

fn packet(by: &str) -> String {
    format!(
        "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n\
<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
<rdf:Description rdf:about=\"\" xmlns:Iptc4xmpExt=\"http://iptc.org/std/Iptc4xmpExt/2008-02-29/\" \
xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" xmp:CreatorTool=\"{TOOL}, {}\" \
Iptc4xmpExt:DigitalSourceType=\"{SOURCE}\"/></rdf:RDF></x:xmpmeta>\n<?xpacket end=\"w\"?>",
        escaped(by)
    )
}

// The same picture with two notes that say a model made it: one in words, and one for programs, as XMP.
// `None` when this is no PNG.
pub fn png(bytes: &[u8], by: &str) -> Option<Vec<u8>> {
    if !bytes.starts_with(START) || bytes.get(12..16)? != b"IHDR" || bytes.len() < HEAD {
        return None;
    }
    // Latin letters only, as this kind of note asks for.
    let plain: String = by.chars().filter(char::is_ascii).collect();
    let words = format!("Source\0Made by an AI model ({plain}) with {TOOL}");
    // The five zeros: the end of the name, not packed, no packing, no language, no translated name.
    let xmp = format!("XML:com.adobe.xmp\0\0\0\0\0{}", packet(by));
    let mut out = bytes[..HEAD].to_vec();
    out.extend(block(b"tEXt", words.as_bytes()));
    out.extend(block(b"iTXt", xmp.as_bytes()));
    out.extend(&bytes[HEAD..]);
    Some(out)
}

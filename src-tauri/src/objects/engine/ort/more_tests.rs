use super::*;

#[test]
fn a_step_and_an_output_are_written_as_the_format_says() {
    let relu = Node {
        does: "Relu",
        takes: &["a"],
        gives: "b",
        with: None,
    };
    let mut wanted = vec![0x3a, 25];
    wanted.extend([0x0a, 12]);
    wanted.extend(b"\x0a\x01a\x12\x01b\x22\x04Relu");
    wanted.extend([0x62, 9]);
    wanted.extend(b"\x0a\x01b\x12\x04\x0a\x02\x08\x01");
    assert_eq!(more(&[relu], &["b"]), wanted);
}

#[test]
fn a_setting_is_a_whole_number_with_its_kind() {
    let cast = Node {
        does: "Cast",
        takes: &[],
        gives: "b",
        with: Some(("to", 1)),
    };
    let wanted = b"\x12\x01b\x22\x04Cast\x2a\x09\x0a\x02to\x18\x01\xa0\x01\x02";
    assert_eq!(cast.bytes(), wanted);
}

#[test]
fn a_long_part_says_its_length_in_two_bytes() {
    let long = part(NAME, &[7; 200]);
    assert_eq!((&long[..3], long.len()), (&[0x0a, 0xc8, 0x01][..], 203));
}

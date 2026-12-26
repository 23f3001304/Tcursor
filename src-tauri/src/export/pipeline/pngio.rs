pub fn rgba(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    let px = match (info.color_type, info.bit_depth) {
        (png::ColorType::Rgba, png::BitDepth::Eight) => buf,
        (png::ColorType::GrayscaleAlpha, png::BitDepth::Eight) => buf
            .chunks_exact(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        _ => return None,
    };
    Some((px, info.width, info.height))
}

pub fn bgra(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let (mut px, w, h) = rgba(bytes)?;
    for p in px.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    Some((px, w, h))
}

#[cfg(test)]
mod tests {
    fn png_of(kind: png::ColorType, px: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, 2, 1);
        enc.set_color(kind);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(px).unwrap();
        drop(wr);
        out
    }

    #[test]
    fn every_kind_of_png_comes_out_as_blue_green_red_alpha() {
        for (kind, px, want) in [
            (
                png::ColorType::Rgba,
                vec![1, 2, 3, 4, 5, 6, 7, 8],
                [3, 2, 1, 4, 7, 6, 5, 8],
            ),
            (
                png::ColorType::Rgb,
                vec![1, 2, 3, 5, 6, 7],
                [3, 2, 1, 255, 7, 6, 5, 255],
            ),
            (
                png::ColorType::GrayscaleAlpha,
                vec![9, 4, 7, 8],
                [9, 9, 9, 4, 7, 7, 7, 8],
            ),
            (
                png::ColorType::Grayscale,
                vec![9, 7],
                [9, 9, 9, 255, 7, 7, 7, 255],
            ),
        ] {
            let (got, w, h) = super::bgra(&png_of(kind, &px)).expect("decodes");
            assert_eq!((got.as_slice(), w, h), (&want[..], 2, 1), "{kind:?}");
        }
        assert!(super::bgra(b"not a png").is_none());
    }
}

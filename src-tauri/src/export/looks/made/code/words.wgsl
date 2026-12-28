// The words of the text the effect is on, as they lie on the picture.
fn p_words(uv: vec2f, lod: f32) -> f32 { return textureSampleLevel(s2, samp, uv, lod).a; }
fn p_word(x: f32, y: f32, r: f32) -> f32 { return p_words(to_px(vec2f(x, y)) / u.size.xy, p_lod(r)); }
fn p_letter_at(i: f32, a: f32, b: f32) -> f32 { return 0.0; }
fn p_word_hole(x: f32, y: f32) -> f32 { return 0.0; }

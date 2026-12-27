use crate::edit::captions::Caption;
use crate::export::looks::core::state::Spoken;

// What is said during the block, word by word, in seconds from its start.
pub fn spoken(captions: &[Caption], from: f32, len: f32) -> Vec<Spoken> {
    let secs = |ms: u32| ms as f32 / 1000.0 - from;
    let of = |c: &Caption| -> Vec<Spoken> {
        if !c.words.is_empty() {
            let own = c.words.iter().map(|w| Spoken {
                text: w.text.trim().to_string(),
                from: secs(w.start_ms),
                to: secs(w.end_ms),
            });
            return own.collect();
        }
        let words: Vec<&str> = c.text.split_whitespace().collect();
        let (a, each) = (
            secs(c.start_ms),
            (c.end_ms.saturating_sub(c.start_ms)) as f32,
        );
        let each = each / 1000.0 / words.len().max(1) as f32;
        let even = words.iter().enumerate().map(|(i, w)| Spoken {
            text: w.to_string(),
            from: a + each * i as f32,
            to: a + each * (i + 1) as f32,
        });
        even.collect()
    };
    let on = |c: &&Caption| secs(c.end_ms) > 0.0 && secs(c.start_ms) < len;
    captions.iter().filter(on).flat_map(of).collect()
}

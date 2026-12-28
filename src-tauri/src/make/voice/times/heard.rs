use crate::edit::captions::CaptionWord;
use crate::make::voice::text::{bare, Token};

// Where each word begins, from what speech recognition heard. The text is known, so what it heard wrong is only
// a gap: the words both have in common, in the same order, keep the times.
pub fn matched(words: &[Token], heard: &[CaptionWord]) -> Vec<Option<u32>> {
    let own: Vec<String> = words.iter().map(|w| bare(w.text)).collect();
    let other: Vec<String> = heard.iter().map(|w| bare(&w.text)).collect();
    let (n, m) = (own.len(), other.len());
    let same = |i: usize, k: usize| !own[i].is_empty() && own[i] == other[k];
    let mut long = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for k in (0..m).rev() {
            long[i][k] = match same(i, k) {
                true => long[i + 1][k + 1] + 1,
                false => long[i + 1][k].max(long[i][k + 1]),
            };
        }
    }
    let mut out = vec![None; n];
    let (mut i, mut k) = (0, 0);
    while i < n && k < m {
        if same(i, k) {
            out[i] = Some(heard[k].start_ms);
            (i, k) = (i + 1, k + 1);
        } else if long[i + 1][k] >= long[i][k + 1] {
            i += 1;
        } else {
            k += 1;
        }
    }
    out
}

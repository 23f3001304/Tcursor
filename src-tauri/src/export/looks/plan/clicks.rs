use crate::export::types::FramePoint;

// A click on the finished video's clock, at its place in the recording.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Click {
    pub out_ms: u32,
    pub at: FramePoint,
}

// INVARIANT: a click belongs to the first output frame that shows it. One inside a removed piece is
// never shown, and one in a clip that is used twice is shown twice.
pub fn on_output(
    plan: &[u64],
    breaks: &[usize],
    fps: u64,
    clicks: &[(u32, FramePoint)],
) -> Vec<Click> {
    let ends = breaks.iter().copied().chain([plan.len()]);
    let mut out = Vec::new();
    let mut from = 0;
    for to in ends {
        let run = &plan[from..to];
        for &(ms, at) in clicks {
            let k = (ms as u64 * fps).div_ceil(1000);
            let j = run.partition_point(|&p| p < k);
            if j < run.len() && (j > 0 || run[0] == k) {
                let out_ms = ((from + j) as u64 * 1000 / fps) as u32;
                out.push(Click { out_ms, at });
            }
        }
        from = to;
    }
    out.sort_by_key(|c| c.out_ms);
    out
}

#[cfg(test)]
#[path = "clicks_tests.rs"]
mod tests;

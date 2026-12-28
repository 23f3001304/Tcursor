use crate::export::remap::TimeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct AudioSeg {
    pub start_s: f64,
    pub end_s: f64,
    pub factor: f64,
    // A scene: the recording has nothing to be heard there.
    pub silent: bool,
}

pub const RAMP_S: f64 = 0.020;

fn num(v: f64) -> String {
    format!("{v}")
}

pub fn atempo_chain(factor: f64) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut f = factor;
    while f > 2.0 + 1e-9 {
        parts.push("atempo=2".into());
        f /= 2.0;
    }
    while f < 0.5 - 1e-9 {
        parts.push("atempo=0.5".into());
        f *= 2.0;
    }
    if (f - 1.0).abs() > 1e-9 {
        parts.push(format!("atempo={}", num(f)));
    }
    parts.join(",")
}

fn secs(v: f64) -> String {
    let s = format!("{v:.6}");
    let kept = s.trim_end_matches('0').len().max(s.len() - 3);
    s[..kept].to_string()
}

fn out_len(s: &AudioSeg) -> f64 {
    ((s.end_s - s.start_s) / s.factor).max(0.0)
}

fn exact_len(s: &AudioSeg) -> String {
    let out = secs(out_len(s));
    format!(",apad=whole_dur={out},atrim=end={out}")
}

fn ramp(s: &AudioSeg) -> String {
    let out = out_len(s);
    let d = RAMP_S.min(out / 2.0);
    if d <= 0.0 {
        return String::new();
    }
    format!(
        ",afade=t=in:st=0:d={d:.3},afade=t=out:st={:.3}:d={d:.3}",
        out - d
    )
}

fn one(input: &str, s: &AudioSeg, output: &str, joined: bool) -> String {
    if s.silent {
        // The beginning of the track, unheard: ffmpeg cannot fill up a stretch that has no sound at all.
        let out = secs(out_len(s));
        return format!(
            "{input}atrim=start=0:end={out},asetpts=PTS-STARTPTS,volume=0{}{output}",
            exact_len(s)
        );
    }
    let tempo = atempo_chain(s.factor);
    let tempo = if tempo.is_empty() {
        String::new()
    } else {
        format!(",{tempo}")
    };
    let join = if joined {
        exact_len(s) + &ramp(s)
    } else {
        String::new()
    };
    format!(
        "{input}atrim=start={}:end={},asetpts=PTS-STARTPTS{tempo}{join}{output}",
        secs(s.start_s),
        secs(s.end_s)
    )
}

pub fn segment_chain(input: &str, segs: &[AudioSeg], output: &str) -> Option<String> {
    let plain = |s: &AudioSeg| (s.factor - 1.0).abs() < 1e-9 && !s.silent;
    let identity = segs.is_empty() || (segs.len() == 1 && plain(&segs[0]));
    if identity {
        return None;
    }
    if segs.len() == 1 {
        return Some(one(input, &segs[0], output, false));
    }
    let n = segs.len();
    let split = format!(
        "{input}asplit={n}{}",
        (0..n).map(|i| format!("[x{i}]")).collect::<String>()
    );
    let branches: Vec<String> = segs
        .iter()
        .enumerate()
        .map(|(i, s)| one(&format!("[x{i}]"), s, &format!("[s{i}]"), true))
        .collect();
    let concat = format!(
        "{}concat=n={n}:v=0:a=1{output}",
        (0..n).map(|i| format!("[s{i}]")).collect::<String>()
    );
    Some(format!("{split};{};{concat}", branches.join(";")))
}

pub fn audio_segs(map: &TimeMap, out_fps: u64, trim_in_q_ms: u64) -> Vec<AudioSeg> {
    let fps = out_fps as f64;
    let origin = (trim_in_q_ms * out_fps + 500) / 1000;
    let mut segs: Vec<AudioSeg> = Vec::new();
    let mut last_clip_end = 0.0;
    for r in map.runs(out_fps) {
        let s = &map.segments()[r.seg];
        let start_s = r.k_start.saturating_sub(origin) as f64 / fps;
        segs.push(AudioSeg {
            start_s,
            end_s: start_s + r.len as f64 * s.factor / fps,
            factor: s.factor,
            silent: map.is_scene(s),
        });
        last_clip_end = (s.clip_end as f64 - trim_in_q_ms as f64) / 1000.0;
    }
    if let Some(last) = segs.last_mut() {
        last.end_s = last.end_s.min(last_clip_end).max(last.start_s);
    }
    segs
}

pub fn audio_origin_q(plan: &[u64], out_fps: u64) -> u64 {
    plan.iter().copied().min().unwrap_or(0) * 1000 / out_fps.max(1)
}

#[cfg(test)]
#[path = "audio_segments_tests.rs"]
mod tests;

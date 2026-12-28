use super::mix::speech::Speech;
use super::mix::{finish, lay, Ducking};
use super::time::clock::FilmClock;
use super::time::place::{placed, Placed};
use crate::edit::sound::{Music, SoundItem};
use crate::edit::speech::Speech as Said;
use crate::make::voice::{keep::find, ready};
use crate::process::proc::{generate_once, tmp_sibling};
use crate::session::paths::ProjectPaths;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::effects::{self, kit::Make};
use crate::sound::music::{self, theory::Key, Ask};
use crate::sound::{RATE, SR};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

// INVARIANT: goes up with every change of how anything sounds. Finished sounds are kept under names made of
// what was asked for, and an old one would go on being played.
const MADE_BY: u32 = 1;
const FILM: &str = "film_sound_";
const PIECE: &str = "music_";
// So many of the last ones stay, for an undo, for a player that still has one open, and because an export
// with other pictures a second makes its own.
const KEPT: usize = 4;

// All sounds that were added to a film, as one file on the clock of the finished film.
pub struct FilmSound<'a> {
    pub sounds: &'a [SoundItem],
    pub clock: &'a FilmClock,
    pub mic_shift_ms: i64,
    pub mic_volume: f32,
}

fn name(kind: &str, of: impl FnOnce(&mut DefaultHasher)) -> String {
    let mut h = DefaultHasher::new();
    MADE_BY.hash(&mut h);
    of(&mut h);
    format!("{kind}{:016x}.wav", h.finish())
}

pub fn wav<W: std::io::Write + std::io::Seek>(x: &Stereo, to: W) -> Result<(), hound::Error> {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::new(to, spec)?;
    let mut all = w.get_i16_writer(x.len() as u32 * 2);
    for (l, r) in x.l.iter().zip(&x.r) {
        for v in [l, r] {
            all.write_sample((v.clamp(-1.0, 1.0) * 32_767.0).round() as i16);
        }
    }
    all.flush()?;
    w.finalize()
}

fn write(x: &Stereo, path: &Path) -> Result<(), String> {
    let tmp = tmp_sibling(path);
    let run = || -> Result<(), hound::Error> {
        let file = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        wav(x, file)
    };
    let made = run().map_err(|e| e.to_string());
    let moved = made.and_then(|()| std::fs::rename(&tmp, path).map_err(|e| e.to_string()));
    if moved.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    moved.map_err(|e| format!("The sound of the film could not be written: {e}"))
}

fn read(path: &Path) -> Option<Stereo> {
    let mut reader = hound::WavReader::open(path).ok()?;
    let mut out = Stereo::default();
    let mut all = reader.samples::<i16>().map_while(Result::ok);
    while let (Some(l), Some(r)) = (all.next(), all.next()) {
        out.l.push(l as f32 / 32_767.0);
        out.r.push(r as f32 / 32_767.0);
    }
    Some(out)
}

// What is asked of the music: its moments on the film's clock, counted from where the piece begins.
pub fn ask(m: &Music, p: &Placed, clock: &FilmClock) -> Ask {
    let on = |ms: u32| -> Option<f32> {
        let all = clock.places(ms).into_iter().map(|t| (t - p.at) as f32);
        all.into_iter().find(|t| *t >= 0.0 && (*t as f64) < p.secs)
    };
    let parts = m.parts.iter();
    Ask {
        style: m.style.clone(),
        secs: p.secs as f32,
        bpm: m.bpm,
        key: m.key.as_deref().and_then(Key::read),
        energy: m.energy.clone(),
        parts: parts.filter_map(|x| Some((on(x.at_ms)?, x.part))).collect(),
        hits: m.hits.iter().filter_map(|t| on(*t)).collect(),
        take: p.item.take,
    }
}

fn piece(folder: &Path, ask: &Ask, used: &mut Vec<String>) -> Result<Stereo, String> {
    let name = name(PIECE, |h| format!("{ask:?}").hash(h));
    let path = folder.join(&name);
    used.push(name);
    if let Some(x) = path.exists().then(|| read(&path)).flatten() {
        return Ok(x);
    }
    let x = music::make(ask).ok_or("This style of music is not known.")?;
    write(&x, &path)?;
    Ok(x)
}

// Something that was said, at both sides.
fn said(folder: &Path, own: &Said) -> Result<Stereo, String> {
    let gone = || "Something that is said in it is not there any more. Say it again.";
    let path = find(folder, &own.file).ok_or_else(gone)?;
    let x = ready::kept(&path)?;
    let [from, to] = own.heard().map(|t| ready::samples(t).min(x.len()));
    Ok(Stereo::from_mono(&x[from..to], 0.0))
}

fn drop_old(folder: &Path, kind: &str, used: &[String]) {
    let made = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    let all = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut old: Vec<PathBuf> = all
        .filter(|f| {
            let name = f.file_name().to_string_lossy().into_owned();
            name.starts_with(kind) && name.ends_with(".wav") && !used.contains(&name)
        })
        .map(|f| f.path())
        .collect();
    old.sort_by_key(|p| std::cmp::Reverse(made(p)));
    for path in old.into_iter().skip(KEPT) {
        let _ = std::fs::remove_file(path);
    }
}

impl FilmSound<'_> {
    fn name(&self, mic: &Path) -> String {
        let file = std::fs::metadata(mic).ok();
        let made = file.as_ref().and_then(|m| m.modified().ok());
        name(FILM, |h| {
            format!("{:?}{:?}", self.sounds, self.clock).hash(h);
            (self.mic_shift_ms, self.mic_volume.to_bits()).hash(h);
            (file.map(|m| m.len()), made).hash(h);
        })
    }

    // The sound of one block by itself, as long as it lasts in the film.
    pub fn one(&self, folder: &Path, p: &Placed, used: &mut Vec<String>) -> Result<Stereo, String> {
        if let Some(m) = p.item.music.as_deref() {
            return piece(folder, &ask(m, p, self.clock), used);
        }
        if let Some(own) = p.item.speech.as_deref() {
            return said(folder, own);
        }
        let make = Make {
            secs: p.secs as f32,
            pitch: p.item.pitch,
            strength: p.item.strength,
            take: p.item.take,
        };
        Ok(effects::make(&p.item.kind, &make).unwrap_or_default())
    }

    fn mix(&self, folder: &Path, mic: &Path, used: &mut Vec<String>) -> Result<Stereo, String> {
        let secs = self.clock.secs();
        let all = placed(self.sounds, self.clock);
        let speech = Speech::of(mic, self.mic_shift_ms, self.mic_volume, self.clock);
        let speech = all
            .iter()
            .fold(speech, |to, p| match p.item.speech.as_deref() {
                Some(own) => to.with(own, p),
                None => to,
            });
        let duck = Ducking::of(&speech, secs);
        let mut out = Stereo::silent((secs * SR as f64).round() as usize);
        for p in all {
            lay(&mut out, &p, &self.one(folder, &p, used)?, &duck);
        }
        finish(&mut out);
        Ok(out)
    }
}

// The file with all sounds that were added to the film, or none when there are none to hear.
pub fn film_sound(paths: &ProjectPaths, of: &FilmSound) -> Result<Option<PathBuf>, String> {
    if placed(of.sounds, of.clock).is_empty() {
        return Ok(None);
    }
    let name = of.name(&paths.mic());
    let out = paths.folder.join(&name);
    generate_once(&out, || {
        let mut used = vec![name.clone()];
        let x = of.mix(&paths.folder, &paths.mic(), &mut used)?;
        write(&x, &out)?;
        drop_old(&paths.folder, FILM, &used);
        drop_old(&paths.folder, PIECE, &used);
        Ok(())
    })?;
    Ok(Some(out))
}

#[cfg(test)]
#[path = "keep_tests.rs"]
mod tests;

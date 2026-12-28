use super::{Reply, Tool};
use crate::ai::director::draft::plan::Act;
use crate::ai::director::draft::time::{say, say_span};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{may, must, Kind};
use crate::ai::director::ops::read::Args;
use crate::edit::ops::api::EditOp;
use crate::edit::ops::sounds::SoundChange;
use crate::edit::sound::SoundItem;
use crate::edit::speech::{Say, Speech, MOST_LETTERS, PACE, SPEECH};
use crate::make::voice::{ear::Whisper, speak, text::sentences, Ear};
use crate::platform::secrets;

const PARAGRAPHS: usize = 24;
// The most paragraphs of one run. At a service each costs the user money.
const MOST: usize = 120;
const PAUSE_MS: u32 = 500;
// What a scene made for a narration has before the first and after the last word.
const BEFORE_MS: u32 = 400;
const AFTER_MS: u32 = 900;

pub const SPEAK: Tool = Tool {
    name: "speak",
    title: "Speaking the text",
    say: "Says a narration with the user's voice of choice and lays it on the timeline, a block for each paragraph. Answers with the ids and when every word begins, so write the pictures after it. In a graphic a moment can be a word that is said, as in \"at\": \"three clicks\". Read how_to voice first.",
    timed: true,
    fields: &[
        must("why", Kind::Words(120), "A few plain words for the user, in their language: Saying the first part."),
        may("say", Kind::Texts(PARAGRAPHS, MOST_LETTERS), "The paragraphs, one after the other, as they are to be spoken."),
        may("id", Kind::Id, "Says this block again with what is given here, and only that. What waits for its words goes along, and on a scene everything behind it does."),
        may("at", Kind::At, "When the first word begins. Without it a scene is made for the narration at the end of the video."),
        may("pause", Kind::Num(0.0, 10.0), "Seconds between two paragraphs, 0.5 when left out."),
        may("voice", Kind::Words(80), "The name of a voice. Leave it out for the one the user chose; a wrong name is answered with the list."),
        may("how", Kind::Words(200), "In ordinary words, such as calm and close. Not every voice understands it."),
        may("pace", Kind::Num(PACE.0, PACE.1), "1 is as the voice speaks by itself."),
        may("language", Kind::Words(12), "As in en or de-AT, when it is not that of the voice."),
    ],
    run,
};

fn told(w: &mut Workspace, asks: Vec<Say>) -> Result<Vec<Speech>, String> {
    let making = &mut w.making;
    let bench = making.bench.clone();
    let bench = bench.ok_or("Nothing can be spoken here. Put the sentences on the screen.")?;
    if making.said + asks.len() > MOST {
        return Err(format!(
            "That would be more than {MOST} paragraphs in one go. Work with what is there."
        ));
    }
    making.said += asks.len();
    let ear = Whisper::set_up();
    let ear = ear.as_ref().map(|e| e as &dyn Ear);
    let count = asks.len() as f32;
    let all = asks.into_iter().enumerate().map(|(i, of)| {
        let part = making
            .watch
            .within(i as f32 / count, (i + 1) as f32 / count);
        speak(&bench, secrets().as_ref(), ear, of, &part)
    });
    all.collect()
}

// When each word is heard, on the clock that all tools use.
fn words(w: &Workspace, s: &SoundItem) -> String {
    let Some(own) = s.speech.as_deref() else {
        return String::new();
    };
    let clock = w.clock();
    let from = clock.nearest(s.start_ms).unwrap_or(0);
    let mut all = own
        .said()
        .map(|w| (clock.recorded_at(from + w.start_ms), w.text));
    let text = own.said().map(|w| w.text).collect::<Vec<_>>().join(" ");
    let mut out = format!(
        "{}, {}, {} says",
        s.id,
        say_span(s.start_ms, s.end_ms),
        own.of.voice
    );
    for line in sentences(&text) {
        let many = line.split_whitespace().count();
        let line: Vec<String> = all
            .by_ref()
            .take(many)
            .map(|(t, w)| format!("{} {w}", say(t)))
            .collect();
        out += &format!("\n  {}", line.join(" | "));
    }
    out
}

fn reply(w: &Workspace, ids: &[String], place: String) -> Reply {
    let blocks = w.draft.sounds.iter().filter(|s| ids.contains(&s.id));
    let blocks: Vec<&SoundItem> = blocks.collect();
    let clock = w.clock();
    let ends = blocks.iter().filter_map(|s| {
        let long = s.speech.as_deref()?.long_ms();
        Some(clock.nearest(s.start_ms)? + long)
    });
    let mut text = place;
    if ends.max().is_some_and(|end| end > clock.finished_ms()) {
        text +=
            " Its end is cut off, because the video ends before it. Give it more time or say less.";
    }
    if blocks
        .iter()
        .any(|s| s.speech.as_deref().is_some_and(|s| s.guessed))
    {
        text += " This voice does not tell when it says a word, so the times are worked out from the sound and can be 0.2 s off.";
    }
    let lines: Vec<String> = blocks.iter().map(|s| words(w, s)).collect();
    Reply::text(format!("{text}\n{}", lines.join("\n")))
}

fn again(w: &mut Workspace, id: &str, a: &Args) -> Result<Reply, String> {
    let old = w.draft.sounds.iter().find(|s| s.id == id);
    let old = old.and_then(|s| s.speech.as_deref());
    let old = old.ok_or_else(|| format!("{id} is nothing that was said"))?;
    let texts: Vec<String> = a.get("say").unwrap_or_default();
    if texts.len() > 1 || a.has("at") || a.has("pause") {
        return Err(
            "With \"id\" one block is said again: one paragraph, and no \"at\" or \"pause\"".into(),
        );
    }
    let of = Say {
        say: texts.into_iter().next().unwrap_or_else(|| old.text()),
        voice: a.text("voice").unwrap_or_else(|| old.of.voice.clone()),
        how: a.text("how").unwrap_or_else(|| old.of.how.clone()),
        pace: a.num("pace").unwrap_or(old.of.pace),
        language: a
            .text("language")
            .unwrap_or_else(|| old.of.language.clone()),
    };
    let was = old.long_ms();
    let said = told(w, vec![of])?.remove(0);
    let now = said.long_ms();
    let with = SoundChange {
        speech: Some(Box::new(said)),
        ..SoundChange::default()
    };
    let op = EditOp::UpdateSound {
        id: id.into(),
        with,
    };
    let acts = w.edit(vec![op]).ok_or("It is said like that already")?;
    w.push_step(&a.text("why").unwrap_or_default(), acts);
    let by = format!("{} s instead of {} s.", say(now), say(was));
    Ok(reply(w, &[id.to_string()], by))
}

fn made(acts: &[Act]) -> Option<String> {
    acts.last()?.made.first().cloned()
}

fn run(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    if let Some(id) = a.text("id") {
        return again(w, &id, a);
    }
    let texts: Vec<String> = a.get("say").ok_or("\"speak\" needs \"say\"")?;
    let ask = |say: String| Say {
        say,
        voice: a.text("voice").unwrap_or_default(),
        how: a.text("how").unwrap_or_default(),
        pace: a.num("pace").unwrap_or(1.0),
        language: a.text("language").unwrap_or_default(),
    };
    let said = told(w, texts.into_iter().map(ask).collect())?;
    let pause = a
        .num("pause")
        .map_or(PAUSE_MS, |s| (s * 1000.0).round() as u32);
    let long: u32 = said.iter().map(Speech::long_ms).sum::<u32>() + pause * (said.len() as u32 - 1);
    let was = w.draft.clone();
    let (mut acts, mut place) = (Vec::new(), format!("{} s.", say(long)));
    let mut at = match a.ms("at") {
        Some(ms) => w
            .clock()
            .nearest(ms)
            .ok_or("Nothing is shown at that moment: it is cut out")?,
        None => {
            let ms = BEFORE_MS + long + AFTER_MS;
            let scene = EditOp::AddScene { at_ms: None, ms };
            acts.extend(w.edit(vec![scene]).ok_or("There is no room for a scene")?);
            let own = made(&acts).and_then(|id| w.draft.clips.iter().find(|c| c.id == id));
            if let Some(c) = own {
                let span = say_span(c.src_in_ms, c.src_out_ms);
                place += &format!(" It stands on the new scene {}, {span}.", c.id);
            }
            w.clock().finished_ms() - ms + BEFORE_MS
        }
    };
    let mut ids = Vec::new();
    for own in said {
        let start_ms = w.clock().recorded_at(at);
        at += own.long_ms() + pause;
        let op = EditOp::AddSound {
            kind: SPEECH.into(),
            start_ms,
            end_ms: start_ms,
            with: SoundChange {
                speech: Some(Box::new(own)),
                ..SoundChange::default()
            },
        };
        let Some(own) = w.edit(vec![op]) else {
            w.draft = was;
            return Err("The video ends before all of it is said. Leave out \"at\" for a scene that is long enough, or say less".into());
        };
        ids.extend(made(&own));
        acts.extend(own);
    }
    w.push_step(&a.text("why").unwrap_or_default(), acts);
    Ok(reply(w, &ids, place))
}

#[cfg(test)]
#[path = "speak_tests.rs"]
mod tests;

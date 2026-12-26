use crate::ai::brief::Brief;
use crate::ai::context::items::Items;
use crate::ai::context::take::{tests::ev, tests::take, Take};
use crate::ai::error::AiError;
use crate::ai::llm::{ollama, vision};
use crate::ai::plan::mapping::Plan;
use crate::ai::plan::schema::{AiAsk, ProposalKind, NEW_ID};
use crate::edit::captions::Caption;
use crate::edit::model::EditDoc;
use crate::edit::ops::api::{apply, EditOp};
use crate::edit::text::TextKind;
use crate::events::model::EventKind::{Down, Move};

type Check = fn(&EditDoc, &Plan) -> bool;

pub(crate) struct Case {
    pub ask: &'static str,
    at_ms: u32,
    picked: &'static [&'static str],
    right: Check,
}

const QUIET: [(u32, u32); 3] = [(8_000, 11_500), (19_000, 24_000), (50_000, 60_000)];
const TYPING: [(u32, u32); 2] = [(12_000, 18_000), (30_000, 41_000)];

pub(crate) fn with_id(op: EditOp, id: &str) -> EditOp {
    let mut v = serde_json::to_value(op).unwrap();
    if v.get("id").is_some_and(|x| x == NEW_ID) {
        v["id"] = id.into();
    }
    serde_json::from_value(v).unwrap()
}

fn scene() -> Take {
    let moves = (0..600).map(|i| i * 100).filter(|t| {
        !QUIET.iter().any(|(s, e)| (*s..*e).contains(t))
            && !TYPING.iter().any(|(s, e)| (*s..*e).contains(t))
    });
    let mut events: Vec<_> = moves.map(|t| ev(t, Move, 600, 400)).collect();
    for (t, x, y) in [
        (4_300, 384, 216),
        (11_800, 960, 540),
        (25_200, 1_536, 162),
        (44_100, 1_440, 864),
    ] {
        events.push(ev(t, Down, x, y));
    }
    events.sort_by_key(|e| e.t);
    let mut t = take(60_000, events);
    t.typing = TYPING
        .iter()
        .flat_map(|(s, e)| (*s..=*e).step_by(250))
        .collect();
    t.silence = Some(QUIET.to_vec());
    for (at_ms, dur_ms) in [
        (4_000, 3_000),
        (14_000, 3_000),
        (25_000, 3_000),
        (44_000, 3_000),
    ] {
        apply(&mut t.doc, EditOp::AddZoom { at_ms, dur_ms });
    }
    let said = [
        (500, 3_000, "Today we set up a new project"),
        (5_000, 7_500, "First open the settings"),
        (24_200, 28_000, "By the way the weather is lovely today"),
        (42_000, 46_000, "Then press save and we are done"),
    ];
    for (i, (start_ms, end_ms, text)) in said.into_iter().enumerate() {
        t.doc.captions.push(Caption {
            id: format!("c{i}"),
            start_ms,
            end_ms,
            text: text.into(),
            words: vec![],
        });
    }
    t
}

fn landed(before: &EditDoc, plan: &Plan) -> EditDoc {
    let ids = |d: &EditDoc| -> Vec<String> {
        let zooms = d.zooms.iter().map(|z| &z.id);
        let effects = d.effects.iter().map(|e| &e.id);
        zooms
            .chain(effects)
            .chain(d.texts.iter().map(|t| &t.id))
            .cloned()
            .collect()
    };
    let (mut doc, mut made) = (before.clone(), String::new());
    for op in plan.proposals.iter().flat_map(|p| p.ops.clone()) {
        let had = ids(&doc);
        apply(&mut doc, with_id(op, &made));
        if let Some(id) = ids(&doc).into_iter().find(|i| !had.contains(i)) {
            made = id;
        }
    }
    doc
}

fn covers(got: &[(u32, u32)], want: &[(u32, u32)]) -> bool {
    let total = |v: &[(u32, u32)]| v.iter().map(|(s, e)| e - s).sum::<u32>() as f32;
    let both = crate::export::pipeline::silence::intersect(got, want);
    total(&both) >= 0.85 * total(want) && total(&both) >= 0.85 * total(got)
}

fn only(p: &Plan, kind: ProposalKind) -> bool {
    !p.proposals.is_empty() && p.proposals.iter().all(|x| x.kind == kind)
}

fn title_at_start(d: &EditDoc, p: &Plan) -> bool {
    let t = d.texts.first();
    only(p, ProposalKind::Text)
        && d.texts.len() == 1
        && t.is_some_and(|t| {
            t.text == "Welcome"
                && t.kind == TextKind::Title
                && t.start_ms <= 500
                && (1_500..=6_000).contains(&t.end_ms)
        })
}

fn quiet_is_cut(d: &EditDoc, p: &Plan) -> bool {
    let cuts: Vec<_> = d.cuts.iter().map(|c| (c.start_ms, c.end_ms)).collect();
    only(p, ProposalKind::Cut) && covers(&cuts, &QUIET)
}

fn second_zoom_is_slower(d: &EditDoc, p: &Plan) -> bool {
    let mut want = scene().doc;
    let z = d.zooms.iter().find(|z| z.id == "z1").unwrap();
    let slower = z.zoom_in_ms > 450 && z.zoom_out_ms > 450;
    want.zooms[1].zoom_in_ms = z.zoom_in_ms;
    want.zooms[1].zoom_out_ms = z.zoom_out_ms;
    only(p, ProposalKind::Change) && slower && want.zooms == d.zooms
}

fn late_zooms_are_gone(d: &EditDoc, p: &Plan) -> bool {
    let left: Vec<_> = d.zooms.iter().map(|z| z.id.as_str()).collect();
    only(p, ProposalKind::Remove) && left == ["z0"]
}

fn typing_is_faster(d: &EditDoc, p: &Plan) -> bool {
    let fast: Vec<_> = d.speed.iter().map(|s| (s.start_ms, s.end_ms)).collect();
    only(p, ProposalKind::Speed) && covers(&fast, &TYPING) && d.speed.iter().all(|s| s.factor > 1.4)
}

pub(crate) const ASKS: [Case; 5] = [
    case(
        "add a title that says Welcome at the start",
        &[],
        title_at_start,
    ),
    case("cut the quiet parts", &[], quiet_is_cut),
    case("make this zoom slower", &["z1"], second_zoom_is_slower),
    case(
        "remove all zooms after ten seconds",
        &[],
        late_zooms_are_gone,
    ),
    case("speed up the typing", &[], typing_is_faster),
];

pub(crate) const MORE: [Case; 7] = [
    case("get rid of this", &["z2"], |d, p| {
        only(p, ProposalKind::Remove) && d.zooms.len() == 3 && d.zooms.iter().all(|z| z.id != "z2")
    }),
    case("zoom out a bit on all the zooms", &[], |d, p| {
        only(p, ProposalKind::Change) && d.zooms.iter().all(|z| z.scale < 2.0)
    }),
    case("cut out the bit about the weather", &[], |d, p| {
        let cuts: Vec<_> = d.cuts.iter().map(|c| (c.start_ms, c.end_ms)).collect();
        only(p, ProposalKind::Cut) && covers(&cuts, &[(24_200, 28_000)])
    }),
    case(
        "write Step 2 at the bottom while I type the second time",
        &[],
        |d, p| {
            only(p, ProposalKind::Text)
                && d.texts.len() == 1
                && d.texts[0].text == "Step 2"
                && d.texts[0].start_ms.abs_diff(30_000) < 1_000
        },
    ),
    case("add some background music", &[], |_, p| {
        p.proposals.is_empty() && p.note.is_some()
    }),
    case("zoom in here", &[], |d, p| {
        only(p, ProposalKind::Zoom)
            && d.zooms.len() == 5
            && d.zooms[4].start_ms.abs_diff(35_000) <= 500
    }),
    case(
        "शुरुआत में नमस्ते लिखो",
        &[],
        |d, p| {
            only(p, ProposalKind::Text)
                && d.texts[0].text.contains("नमस्ते")
                && d.texts[0].start_ms <= 500
        },
    ),
];

const fn case(ask: &'static str, picked: &'static [&'static str], right: Check) -> Case {
    Case {
        ask,
        at_ms: 35_000,
        picked,
        right,
    }
}

impl Case {
    pub fn try_with(
        &self,
        answer: impl Fn(&Brief) -> Result<String, AiError>,
    ) -> (bool, Result<Plan, AiError>) {
        let take = scene();
        let ask = AiAsk {
            text: self.ask.into(),
            at_ms: self.at_ms,
            selected: self.picked.iter().map(|s| s.to_string()).collect(),
        };
        let items = Items::of(&take.doc, take.dur_ms, &ask.selected);
        let plan = crate::ai::run::think(&take, &items, &take.clicks(), Some(&ask), &[], answer);
        let right = |p: &Plan| (self.right)(&landed(&take.doc, p), p);
        (plan.as_ref().is_ok_and(right), plan)
    }
}

fn run(cases: &[Case]) {
    let runs: u32 = env("TCURSOR_AI_RUNS").map_or(3, |n| n.parse().unwrap());
    let installed = ollama::list_models().unwrap();
    let model = crate::ai::commands::pick_model(env("TCURSOR_AI_MODEL"), &installed).unwrap();
    let thinks = vision::abilities(&model).thinks;
    let mut failed = Vec::new();
    for c in cases {
        let mut right = 0;
        for _ in 0..runs {
            let t0 = std::time::Instant::now();
            let raw = std::cell::RefCell::new(String::new());
            let (ok, plan) = c.try_with(|b| {
                if env("TCURSOR_AI_SHOW").is_some() {
                    println!("{}\n----\n{}\n====", b.system, b.user);
                }
                let got = ollama::chat(&ollama::Turn {
                    model: &model,
                    system: &b.system,
                    user: &b.user,
                    images: &[],
                    shape: &b.shape,
                    window: b.window,
                    thinks,
                })?;
                *raw.borrow_mut() = got.clone();
                Ok(got)
            });
            right += ok as u32;
            let mark = if ok { "ok  " } else { "MISS" };
            println!(
                "{mark} {:5.1}s {}\n       {}",
                t0.elapsed().as_secs_f32(),
                c.ask,
                raw.borrow()
            );
            if let Ok(note) = plan.map(|p| p.note) {
                println!("       note: {note:?}");
            }
        }
        println!("== {right} of {runs}: {}", c.ask);
        if right < runs {
            failed.push(c.ask);
        }
    }
    assert!(failed.is_empty(), "not every time: {failed:?}");
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[test]
#[ignore = "asks a real local model: needs Ollama running with a chat model"]
fn the_five_everyday_requests_work_every_time() {
    run(&ASKS);
}

#[test]
#[ignore = "asks a real local model: needs Ollama running with a chat model"]
fn requests_the_prompt_was_not_written_for_work_too() {
    run(&MORE);
}

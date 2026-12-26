use crate::ai::brief::brief;
use crate::ai::context::items::Items;
use crate::ai::context::take::Take;
use crate::ai::error::AiError;
use crate::ai::frames::{extract, sample};
use crate::ai::llm::ollama::{self, Turn};
use crate::ai::llm::vision;
use crate::ai::plan::mapping::{read_plan, Plan, Reading};
use crate::ai::plan::narrate::why_for;
use crate::ai::plan::schema::{AiAsk, AiRun, ClickAt};
use crate::session::paths::ProjectPaths;

pub fn propose(
    paths: &ProjectPaths,
    model: Option<String>,
    ask: Option<AiAsk>,
) -> Result<AiRun, AiError> {
    let t0 = std::time::Instant::now();
    let ask = ask.filter(|a| !a.text.trim().is_empty());
    let model = crate::ai::commands::pick_model(model, &ollama::list_models()?)?;
    let can = vision::abilities(&model);
    let take = Take::load(paths)?;
    let picked = ask.as_ref().map_or(&[][..], |a| &a.selected);
    let items = Items::of(&take.doc, take.dur_ms, picked);
    let clicks = take.clicks();

    let seen = if can.vision {
        let times = look_at(&take, &items, &clicks, ask.as_ref());
        extract::jpegs_at(&paths.folder.to_string_lossy(), &times, extract::LONG_EDGE)
    } else {
        Vec::new()
    };
    let seen_at: Vec<u32> = seen.iter().map(|(at, _)| at.t_ms).collect();
    let images: Vec<String> = seen
        .iter()
        .map(|(_, b)| crate::export::preview::base64_encode(b))
        .collect();

    let plan = think(&take, &items, &clicks, ask.as_ref(), &seen_at, |brief| {
        ollama::chat(&Turn {
            model: &model,
            system: &brief.system,
            user: &brief.user,
            images: &images,
            shape: &brief.shape,
            window: brief.window,
            thinks: can.thinks,
        })
    })?;
    Ok(AiRun {
        vision: can.vision,
        frames: images.len(),
        elapsed_ms: t0.elapsed().as_millis() as u64,
        proposals: plan.proposals,
        note: plan.note,
        model,
    })
}

pub(crate) fn think(
    take: &Take,
    items: &Items,
    clicks: &[ClickAt],
    ask: Option<&AiAsk>,
    seen_at: &[u32],
    answer: impl Fn(&crate::ai::brief::Brief) -> Result<String, AiError>,
) -> Result<Plan, AiError> {
    let raw = answer(&brief(take, items, ask, seen_at))?;
    let reading = Reading {
        dur_ms: take.dur_ms,
        clicks,
        doc: &take.doc,
        items,
        asked: ask.is_some(),
        sees: !seen_at.is_empty(),
        gone: &[],
    };
    let mut plan = read_plan(&raw, &reading).ok_or_else(AiError::unreadable)?;
    for p in plan.proposals.iter_mut().filter(|p| p.why.is_empty()) {
        p.why = why_for(p.kind, p.at_ms, &take.log, take.shift);
    }
    Ok(plan)
}

fn look_at(
    take: &Take,
    items: &Items,
    clicks: &[ClickAt],
    ask: Option<&AiAsk>,
) -> Vec<sample::FrameAt> {
    let (asked, most) = match ask {
        Some(a) => {
            let picked = items.picked().map(|i| i.from + (i.to - i.from) / 2);
            let here = a.at_ms.min(take.dur_ms.saturating_sub(1));
            (
                std::iter::once(here).chain(picked).collect(),
                sample::ASKED_FRAMES,
            )
        }
        None => (Vec::new(), sample::MAX_FRAMES),
    };
    let click_times: Vec<u32> = clicks.iter().map(|c| c.t_ms).collect();
    sample::sample_times(
        &asked,
        &click_times,
        &take.layout_times(),
        take.dur_ms,
        most,
    )
}

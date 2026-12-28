use super::play::Player;
use super::stage::Stage;
use super::watch::Watch;
use crate::shoot::desktop::YOURS;
use crate::shoot::eyes::{Ask, Eyes, Next};
use crate::shoot::page::thing::{Sort, Thing};
use crate::shoot::steps::{Act, Step};

const MOST: usize = 12;
const MOST_WRONG: usize = 3;
const MOST_STOPS: usize = 4;
const LONG_NAME: usize = 70;

// A calm walk down the page, from one heading to the next, and back up. For when there is no model.
pub fn walk(things: &[Thing], [_, h]: [f32; 2]) -> Vec<Step> {
    let mut stops: Vec<&Thing> = things
        .iter()
        .filter(|t| t.sort == Sort::Heading && !t.name.is_empty() && t.name.len() <= LONG_NAME)
        .collect();
    stops.sort_by(|a, b| a.at[1].total_cmp(&b.at[1]));
    let mut on: Vec<&Thing> = Vec::new();
    for t in stops {
        let far = on
            .last()
            .map_or(t.at[1] > h * 0.6, |l| t.at[1] - l.at[1] > h * 0.6);
        if far && on.iter().all(|o| o.name != t.name) {
            on.push(t);
        }
    }
    // Spread over the whole page when there are more than somebody wants to see.
    let n = on.len().min(MOST_STOPS);
    let mut steps: Vec<Step> = (0..n)
        .map(|i| on[i * on.len() / n])
        .map(|t| Step::new(Act::Scroll, &t.name, ""))
        .collect();
    let top = things
        .iter()
        .find(|t| t.sort == Sort::Heading && t.shown([1e5, h]) > 0.9);
    if let (Some(top), false) = (top, steps.is_empty()) {
        steps.push(Step::new(Act::Scroll, &top.name, ""));
    }
    if steps.is_empty() {
        steps.push(Step {
            secs: 3.0,
            ..Step::default()
        });
    }
    steps
}

// The steps that show what somebody wants to see. A model finds them by trying, one after the other, and every
// one goes through the same rules as in a demo.
pub fn plan(
    stage: &mut dyn Stage,
    eyes: &mut dyn Eyes,
    show: &str,
    watch: &Watch,
) -> Result<Vec<Step>, String> {
    let things = stage.things()?;
    let (mut steps, mut done, mut wrong) = (Vec::new(), Vec::new(), 0);
    while steps.len() < MOST && wrong < MOST_WRONG {
        watch.check()?;
        watch.say("Looking at the page", steps.len() as f32 / MOST as f32);
        let (now, view) = (stage.things()?, stage.view(None)?);
        let ask = Ask {
            show,
            done: &done,
            things: &now,
        };
        let step = match eyes.next(&view, &ask) {
            Ok(Next::Do(s)) => s,
            Ok(Next::Done) => break,
            // Without a model the page itself is the plan.
            Err(_) if steps.is_empty() => return Ok(walk(&things, stage.size())),
            Err(e) => return Err(e),
        };
        let mut p = Player::new(&mut *stage, &mut *eyes, watch, 1.0, None);
        match p.play(std::slice::from_ref(&step)) {
            Ok(()) => {
                done.push(step.say());
                steps.push(step);
            }
            Err(e) if [super::STOPPED, YOURS].contains(&e.why.as_str()) => return Err(e.why),
            Err(e) => {
                wrong += 1;
                done.push(format!("{} did not work: {}", step.say(), e.why));
            }
        }
    }
    match steps.is_empty() {
        true => Ok(walk(&things, stage.size())),
        false => Ok(steps),
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

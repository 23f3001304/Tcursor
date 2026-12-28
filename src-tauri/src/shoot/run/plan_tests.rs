use super::*;
use crate::shoot::eyes::Blind;
use crate::shoot::run::fake::{thing, FakeStage};
use crate::shoot::run::stage::View;

const SIZE: [f32; 2] = [1280.0, 720.0];

fn page(n: usize) -> Vec<Thing> {
    let mut all = vec![
        thing(100, "Buy now", Sort::Button, [900.0, 20.0, 90.0, 40.0]),
        thing(101, "Start", Sort::Button, [100.0, 300.0, 90.0, 40.0]),
    ];
    for i in 0..n {
        let at = [100.0, 80.0 + 600.0 * i as f32, 500.0, 50.0];
        all.push(thing(i as u32, &format!("Part {i}"), Sort::Heading, at));
    }
    all
}

fn names(steps: &[Step]) -> Vec<&str> {
    steps.iter().map(|s| s.on.as_str()).collect()
}

#[test]
fn a_walk_goes_down_the_page_and_back_up() {
    assert_eq!(names(&walk(&page(3), SIZE)), ["Part 1", "Part 2", "Part 0"]);
    let long = walk(&page(13), SIZE);
    assert_eq!(
        names(&long),
        ["Part 1", "Part 4", "Part 7", "Part 10", "Part 0"]
    );
    let short = walk(&page(1), SIZE);
    assert_eq!(
        (short.len(), short[0].act, short[0].secs),
        (1, Act::Wait, 3.0)
    );
}

// A model that proposes these steps in turn.
struct Says(Vec<Next>, Vec<Vec<String>>);

impl Eyes for Says {
    fn find(&mut self, _: &View, _: &str) -> Result<Option<[f32; 2]>, String> {
        Ok(None)
    }

    fn next(&mut self, _: &View, ask: &Ask) -> Result<Next, String> {
        self.1.push(ask.done.to_vec());
        Ok(self.0.remove(0))
    }
}

#[test]
fn a_model_plans_by_trying_and_hears_what_did_not_work() {
    let click = |on: &str| Next::Do(Step::new(Act::Click, on, ""));
    let mut eyes = Says(
        vec![click("Buy now"), click("Start"), Next::Done],
        Vec::new(),
    );
    let mut s = FakeStage::new(page(2), |p, _| p.picture += 1);
    let steps = plan(&mut s, &mut eyes, "how it starts", &Watch::default()).unwrap();
    assert_eq!(names(&steps), ["Start"]);
    assert_eq!(s.page.pressed, [101], "never the button that buys");
    assert!(eyes.1[1][0].contains("did not work") && eyes.1[2][1] == "Click \"Start\"");
}

#[test]
fn without_a_model_or_a_plan_the_page_is_walked_through() {
    let mut s = FakeStage::new(page(3), |_, _| {});
    let steps = plan(&mut s, &mut Blind, "all of it", &Watch::default()).unwrap();
    assert_eq!(steps.len(), 3);
    let mut eyes = Says(vec![Next::Done], Vec::new());
    assert_eq!(
        plan(&mut s, &mut eyes, "", &Watch::default())
            .unwrap()
            .len(),
        3
    );
}

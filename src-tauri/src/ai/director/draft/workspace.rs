use super::keep::replay;
use super::plan::{act, settled, Act, Plan, Step};
use super::sight::Sight;
use super::time::Clock;
use crate::ai::context::take::Take;
use crate::ai::director::board::Board;
use crate::ai::director::eyes::Eyes;
use crate::ai::director::tools::making::Making;
use crate::ai::director::tools::outside::Outside;
use crate::ai::error::AiError;
use crate::edit::model::EditDoc;
use crate::edit::ops::api::EditOp;
use crate::make::setup::Bench;
use crate::session::paths::ProjectPaths;

// The most pictures of one run. Every picture is sent again with each question that follows it.
pub const MOST_PICTURES: usize = 28;

// One recording on the AI's table: the facts about it, a draft of its edit, and the steps so far.
// INVARIANT: nothing here writes the project. Only the user's Keep does (`desk::keep`).
pub struct Workspace {
    pub outside: Outside,
    pub take: Take,
    pub has_webcam: bool,
    pub draft: EditDoc,
    pub board: Board,
    // The board as pictures, for the user.
    pub sketch: Vec<String>,
    // Who wants to see it as soon as it is drawn.
    pub drawn: Option<Box<dyn Fn(&[String]) + Send>>,
    pub steps: Vec<Step>,
    pub done: Option<String>,
    pub eyes: Box<dyn Eyes>,
    pub pictures: usize,
    pub making: Making,
    pub(super) sight: Sight,
}

impl Workspace {
    pub fn open(paths: &ProjectPaths) -> Result<Self, AiError> {
        let take = Take::load(paths)?;
        let eyes = crate::ai::director::eyes::live::LiveEyes::new(paths);
        let has_webcam = paths.webcam().exists();
        let mut own = Self::with(take, has_webcam, Box::new(eyes));
        own.making.bench = Some(Bench::of_user());
        own.outside.project = Some(paths.folder.clone());
        Ok(own)
    }

    pub fn with(take: Take, has_webcam: bool, eyes: Box<dyn Eyes>) -> Self {
        Self {
            outside: Outside::default(),
            draft: take.doc.clone(),
            take,
            has_webcam,
            board: Board::default(),
            sketch: Vec::new(),
            drawn: None,
            steps: Vec::new(),
            done: None,
            eyes,
            pictures: 0,
            making: Making::default(),
            sight: Sight::default(),
        }
    }

    // The last moment that can be named: the end of the recording, or of the scenes after it.
    pub fn ends_ms(&self) -> u32 {
        self.draft.with_scenes(self.take.dur_ms)
    }

    pub fn clock(&self) -> Clock {
        Clock::of(&self.draft, self.take.dur_ms)
    }

    // The ops of one edit, or `None` when they left the draft as it was.
    pub fn edit(&mut self, ops: Vec<EditOp>) -> Option<Vec<Act>> {
        let (mut next, mut newest) = (self.draft.clone(), None);
        let acts: Option<Vec<Act>> = ops
            .into_iter()
            .map(|op| act(&mut next, op, &mut newest))
            .collect();
        let acts = acts.filter(|_| next != self.draft)?;
        self.draft = next;
        Some(acts)
    }

    pub fn push_step(&mut self, why: &str, acts: Vec<Act>) {
        self.steps.push(Step {
            id: format!("s{}", self.steps.len() + 1),
            why: why.to_string(),
            acts,
            ..Default::default()
        });
    }

    // A plan that was made elsewhere on the same draft: by a Claude that has its own workspace.
    pub fn take_over(&mut self, plan: Plan) {
        replay(&mut self.draft, &plan, &[]);
        self.done = Some(plan.note).filter(|n| !n.is_empty());
        self.sketch = plan.sketch;
        self.steps = plan.steps;
    }

    pub fn plan(&self) -> Plan {
        Plan {
            steps: settled(&self.steps, &self.draft),
            note: self.done.clone().unwrap_or_default(),
            sketch: self.sketch.clone(),
        }
    }
}

use super::{Reply, Tool};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{must, Kind};
use crate::ai::director::ops::read::Args;
use crate::ai::director::prompt::how;

pub const HOW_TO: Tool = Tool {
    name: "how_to",
    title: "Looking up how it is made",
    say: "How a film is thought out, and how to write your own text, effects and graphics: every key, what looks good, and whole examples. story: what happens in a film, before any picture: who wants what, what is in the way, where it turns. films: how to write a film that is not like every other one, and how one thing turns into the next; for launch videos, brand films and all that follow. explainers: a question, how it works, the answer. essays: somebody speaks and the picture shows it. voice: how to write a narration, have it spoken, and set pictures to its words. shots: what a video made from a recording is built of. text: letters, layout, grounds. movement: how letters come, change and go. marks: shapes drawn with the words, such as bubbles, carets, ticks and arrows. texture: what letters are made of, and drawing around them. effects: effects of your own for the picture, the window, a cut, or in space. styles: looks out of dots, signs, print, screens, drawing, materials, colour, time and light, and flash cuts; which of them for what. objects: effects, words and graphics for one thing alone, or for all but it. cuts: change-overs out of grids, blocks and letters, and which of them for what. graphics: which graphic for what, how it looks right, where it stands. charts: every kind of chart. drawing: every kind of part, movement, characters. letters: words that are typed, that come one by one, and one word in a line that is different. space: a room with solid things in it, 3D models, a camera. world: a story in such a room: bodies cut open, labels that hold on to them, streams, an eye that goes from place to place. scenes: film without the recording, the recording inside a graphic, flights over a sheet. sound: every sound effect and style of music, where they go and how loud. formulas: what a formula may say. assets: making pictures and 3D models of your own. rendered: real objects, light and a camera, rendered in Blender: the strongest pictures of a film. demos: filming a website, and scripts for After Effects.",
    timed: false,
    fields: &[must("about", Kind::Pick(&how::TOPICS), "")],
    run: read,
};

fn read(_: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let about = a.text("about").unwrap_or_default();
    how::part(&about)
        .map(Reply::text)
        .ok_or_else(|| "there is no such part".to_string())
}

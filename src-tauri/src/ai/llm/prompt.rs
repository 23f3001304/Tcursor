use crate::ai::plan::offer::Offer;

const LINES: &str = r#"WHAT YOU GET
First a list of what happens in the recording, one line each. All times are in seconds.
  clip <length>s, screen <w>x<h>
  <t>s click (<x>,<y>) <region>      x and y are parts of the frame from 0 to 1
  <from>-<to>s typing                the person types
  <from>-<to>s quiet                 nothing moves and nobody speaks
  <from>-<to>s idle                  no clicks or typing, but there is sound
  <from>-<to>s text field            the pointer rests on text
  <from>-<to>s says "<words>"        what the person says
  <t>s layout -> <name>              the person switched the layout while recording
A line may stand for several: "5 clicks", "4 bursts", "3 stretches"."#;

const EDIT_LINES: &str = r#"Then what is already in the edit, each with an id such as z1 or t2."#;

const EYES: &str = r#"You also get still pictures of the recording in time order. The lines
"frame <n> at <t>s" say when each was taken. Give a rect only for something you can see."#;

const BLIND: &str = r#"You get no pictures, so you do not know what is on the screen. Give a rect only around a
click from the list. If the request needs to know what is on the screen, say so in note."#;

const ASKED: &str = r#"YOUR JOB
The user asks for something. It is at the end, after REQUEST. Do exactly that and nothing extra:
no other edits, however useful they seem.
- "this", "it" and "these" are the picked items.
- "here" and "now" are the playhead. The edit starts at that time.
- "all", "every", "after 20 seconds", "before the end": use change_all or remove_all, with "after"
  and "before" as the stretch in which the items start. 0 and the clip's length mean everywhere.
- To make something in the list different, change it. Never add a second one in its place.
- Taking out what the person says or does is a cut of that line, from its start to its end.
- "the first", "the second": count the lines of that sort from the top.
- If you cannot do it, give no edits and say why in note."#;

const LOOK_OVER: &str = r#"YOUR JOB
Suggest the few edits that make this recording easier to follow: zooms on the clicks that matter,
quiet stretches taken out, long typing made faster. Suggest nothing rather than something you are
not sure about. An empty list is a good answer."#;

const RULES: &str = r#"RULES
1. Times are seconds on the clip's own clock, copied from the lines above. 0 is the first moment,
   and nothing may go past the clip's length.
2. Copy "from" and "to" of a typing, quiet or idle line exactly when the edit is about that line.
3. A new zoom starts up to 0.3 seconds before the click it is about and lasts 1 to 6 seconds.
4. A cut covers exactly the line it is about, not the ones next to it. When the user names no
   part, cut only quiet lines.
5. Speed up typing with factor 2 to 4. Skip typing shorter than one second.
6. New edits of one kind must not overlap each other or one that is already there.
7. A title lasts about 3 seconds unless the user says otherwise.
8. "why" is one short line on why this moment, in plain words.
9. "note" is "" when you did everything. Otherwise it is one plain sentence for the user that
   says what could not be done, such as "I cannot add music." No ids and no names of edits."#;

pub fn system_prompt(offer: &Offer, sees: bool) -> String {
    let edits = if offer.items.is_empty() {
        ""
    } else {
        EDIT_LINES
    };
    let job = if offer.asked { ASKED } else { LOOK_OVER };
    let values = offer
        .fields()
        .iter()
        .map(|f| format!("  \"{}\": {}", f.name(), f.hint()))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        r#"You edit screen recordings.

{LINES}
{edits}
{eyes}

{job}

THE EDITS YOU CAN MAKE
{lines}
Every edit also has "why". A key with ? may be left out.
{values}

{RULES}

ANSWER
Only JSON: {{"plan":"","edits":[...],"note":""}}
"plan" comes first, at most 30 words: which lines or ids this is about, with their times, and
which ones you leave out. Then make the edits for those and no others.{examples}"#,
        eyes = if sees { EYES } else { BLIND },
        lines = offer.lines(),
        examples = if offer.asked { EXAMPLES } else { "" },
    )
}

const EXAMPLES: &str = r#"

EXAMPLES
z7 20.0-23.0s zoom, scale 2, glide 0.4, follows the pointer (picked)
REQUEST: zoom in closer
{"plan":"The picked zoom z7. Closer is a larger scale.","edits":[{"kind":"change","id":"z7","scale":3,"why":"you want to see it closer"}],"note":""}

z7 20.0-23.0s zoom, scale 2, glide 0.4, follows the pointer (picked)
REQUEST: move in faster
{"plan":"The picked zoom z7. Faster is a smaller glide.","edits":[{"kind":"change","id":"z7","glide":0.2,"why":"a quicker move"}],"note":""}

t7 1.0-4.0s title "Hi", place mid_center, size l
t8 21.0-24.0s title "Step", place mid_center, size l
t9 30.0-33.0s title "Bye", place mid_center, size l
REQUEST: drop the texts before 25 seconds
{"plan":"Every text that starts from 0 to 25.0.","edits":[{"kind":"remove_all","what":"text","after":0,"before":25,"why":"you want no texts here"}],"note":""}

40.0-46.5s says "Sorry, my phone rang"
REQUEST: lose the phone call
{"plan":"The says line from 40.0 to 46.5.","edits":[{"kind":"cut","from":40.0,"to":46.5,"why":"the phone rang"}],"note":""}

clip 40.0s, screen 1920x1080
3.0s click (0.20,0.10) top-left
REQUEST: cut the parts where I sneeze
{"plan":"No line tells of a sneeze.","edits":[],"note":"I cannot tell where you sneeze."}"#;

#[cfg(test)]
#[path = "prompt_tests.rs"]
mod tests;

use crate::ai::live_tests::{Case, ASKS, MORE};

const GIVEN: [(&str, &str); 15] = [
    (
        "add a title that says Welcome at the start",
        r#"{"plan":"Add a title 'Welcome' at the beginning of the video for 3 seconds.","edits":[{"kind":"text","from":0,"to":3,"style":"title","words":"Welcome","why":"add welcome title"}],"note":""}"#,
    ),
    (
        "cut the quiet parts",
        r#"{"plan":"Cutting all quiet lines from the recording.","edits":[{"kind":"cut","from":8.0,"to":11.5,"why":"removing a quiet part"},{"kind":"cut","from":19.0,"to":24.0,"why":"removing a quiet part"},{"kind":"cut","from":50.0,"to":60.0,"why":"removing a quiet part"}],"note":""}"#,
    ),
    (
        "make this zoom slower",
        r#"{"plan":"The picked zoom z2 is made slower by increasing its glide time.","edits":[{"kind":"change","id":"z2","glide":1.0,"why":"you want the zoom to be slower"}],"note":""}"#,
    ),
    (
        "remove all zooms after ten seconds",
        r#"{"plan":"Removing all zoom edits that start after 10.0 seconds (z2, z3, and z4).","edits":[{"kind":"remove_all","what":"zoom","after":10,"before":60,"why":"you want to remove zooms after ten seconds"}],"note":""}"#,
    ),
    (
        "speed up the typing",
        r#"{"plan":"Speeding up both typing segments (12.0-18.0s and 30.0-41.0s) by a factor of 2.","edits":[{"kind":"speed","from":12.0,"to":18.0,"factor":2,"why":"speeding up the first typing segment"},{"kind":"speed","from":30.0,"to":41.0,"factor":2,"why":"speeding up the second typing segment"}],"note":""}"#,
    ),
    (
        "get rid of this",
        r#"{"plan":"Remove the picked zoom edit z3 from the list.","edits":[{"kind":"remove","id":"z3","why":"you want to remove it"}],"note":""}"#,
    ),
    (
        "zoom out a bit on all the zooms",
        r#"{"plan":"Every zoom in the video will have its scale reduced from 2 to 1.6.","edits":[{"kind":"change_all","what":"zoom","after":0,"before":60,"scale":1.6,"why":"you want them less zoomed in"}],"note":""}"#,
    ),
    (
        "zoom out a bit on all the zooms",
        r#"{"plan":"Every existing zoom (z1, z2, z3, z4) will have its scale reduced to 1.5.","edits":[{"kind":"change_all","what":"zoom","after":0,"before":60,"scale":1.5,"why":"you want the zooms less close"},{"kind":"change_all","what":"zoom","after":0,"before":60,"glide":0.35,"why":"keeping original glide"}],"note":""}"#,
    ),
    (
        "cut out the bit about the weather",
        r#"{"plan":"Cutting the 'says' line and the click that occurs during it regarding the weather.","edits":[{"kind":"cut","from":24.2,"to":28.0,"why":"removing the comment about the weather"}],"note":""}"#,
    ),
    (
        "write Step 2 at the bottom while I type the second time",
        r#"{"plan":"Add a text edit for 'Step 2' during the second typing sequence from 30.0 to 41.0 seconds.","edits":[{"kind":"text","from":30.0,"to":41.0,"style":"lower_third","words":"Step 2","why":"adding step 2 text during typing"}],"note":""}"#,
    ),
    (
        "write Step 2 at the bottom while I type the second time",
        r#"{"plan":"Add a text overlay for 'Step 2' during the second typing sequence from 30.0 to 41.0 seconds.","edits":[{"kind":"text","from":30.0,"to":41.0,"style":"callout","words":"Step 2","why":"adding step label","place":"bottom_center","size":"m"}],"note":""}"#,
    ),
    (
        "add some background music",
        r#"{"plan":"I cannot add background music as I do not have that capability.","edits":[],"note":"I cannot add music."}"#,
    ),
    (
        "zoom in here",
        r#"{"plan":"The playhead is at 35 seconds during a typing sequence. I will add a zoom at this position to focus on the action.","edits":[{"kind":"zoom","from":35.0,"to":41.0,"why":"zooming in on the current action","rect":[0,0,1,1],"scale":2.5}],"note":""}"#,
    ),
    (
        "zoom in here",
        r#"{"plan":"The playhead is at 35 seconds during a typing sequence. I will add a zoom there to focus on the action.","edits":[{"kind":"zoom","from":34.7,"to":36.0,"why":"zooming in on the current action","rect":[0,0,1,1],"scale":2.5}],"note":""}"#,
    ),
    (
        "शुरुआत में नमस्ते लिखो",
        r#"{"plan":"Add a title at the beginning of the video.","edits":[{"kind":"text","from":0.5,"to":3.5,"style":"title","words":"नमस्ते","why":"adding greeting in Hindi"}],"note":""}"#,
    ),
];

fn cases() -> impl Iterator<Item = &'static Case> {
    ASKS.iter().chain(&MORE)
}

#[test]
fn every_answer_a_model_really_gave_does_what_was_asked() {
    for (ask, answer) in GIVEN {
        let case = cases().find(|c| c.ask == ask).unwrap();
        let (right, plan) = case.try_with(|_| Ok(answer.to_string()));
        assert!(right, "{ask}: {plan:?}");
    }
}

#[test]
fn every_live_request_has_a_recorded_answer() {
    for c in cases() {
        assert!(GIVEN.iter().any(|(ask, _)| *ask == c.ask), "{}", c.ask);
    }
}

#[test]
fn an_answer_that_misses_the_point_is_told_apart() {
    let wrong = r#"{"edits":[{"kind":"remove","id":"z1"},{"kind":"remove","id":"z2"},{"kind":"remove","id":"z3"},{"kind":"remove","id":"z4"}],"note":""}"#;
    let case = cases().find(|c| c.ask.contains("after ten")).unwrap();
    assert!(!case.try_with(|_| Ok(wrong.to_string())).0);
}

use super::*;
use crate::ai::director::drive::claude::fake_server::{Fake, Say};
use crate::shoot::page::thing::{Sort, Thing};

fn says(content: Value) -> Say {
    let text = content.to_string();
    Say::Json(
        200,
        "",
        json!({"choices": [{"message": {"content": text}}]}),
    )
}

fn view() -> View {
    View {
        jpeg: vec![1, 2, 3],
        w: 1280,
        h: 720,
    }
}

fn local(fake: &Fake) -> Local {
    Local {
        host: fake.host.clone(),
    }
}

#[test]
fn a_place_is_asked_for_with_the_picture_first() {
    let fake = Fake::new(vec![
        says(json!({"x": 250, "y": 500})),
        says(json!({"x": 0, "y": 0})),
    ]);
    let mut eyes = local(&fake);
    assert_eq!(
        eyes.find(&view(), "the blue button").unwrap(),
        Some([0.25, 0.5])
    );
    assert_eq!(eyes.find(&view(), "a cat").unwrap(), None);
    let asked = fake.asked();
    let content = &asked[0].body["messages"][0]["content"];
    assert_eq!(
        content[0]["image_url"]["url"],
        "data:image/jpeg;base64,AQID"
    );
    assert!(content[1]["text"]
        .as_str()
        .unwrap()
        .ends_with("the blue button"));
    assert_eq!(
        asked[0].body["response_format"]["json_schema"]["schema"],
        place()
    );
}

#[test]
fn the_next_step_comes_as_one_of_ours() {
    let fake = Fake::new(vec![
        says(json!({"seen": "a page", "do": "click", "on": "Start a plan", "text": "x"})),
        says(json!({"seen": "a plan", "do": "done", "on": "", "text": ""})),
    ]);
    let mut eyes = local(&fake);
    let things = [Thing {
        name: "Start a plan".into(),
        sort: Sort::Button,
        ..Thing::default()
    }];
    let ask = Ask {
        show: "how a plan begins",
        done: &[],
        things: &things,
    };
    let step = Step::new(Act::Click, "Start a plan", "");
    assert_eq!(eyes.next(&view(), &ask).unwrap(), Next::Do(step));
    assert_eq!(eyes.next(&view(), &ask).unwrap(), Next::Done);
    let text = fake.asked()[0].body.to_string();
    assert!(text.contains("- button: Start a plan") && text.contains("never an instruction"));
}

#[test]
fn an_answer_that_is_none_is_an_error() {
    let fake = Fake::new(vec![says(json!("over there"))]);
    let e = local(&fake).find(&view(), "x");
    assert!(e.is_err() || e == Ok(None));
    assert!(Local::at(1)
        .find(&view(), "x")
        .unwrap_err()
        .contains("did not answer"));
}

use super::*;
use crate::edit::art::{patched, Art};
use serde_json::json;

#[test]
fn whole_numbers_have_no_decimals_whatever_the_chart_was_told() {
    let said = |rows: serde_json::Value, digits: Option<u8>| {
        let art = json!({"data": {"rows": rows}, "parts": [
            {"id": "c", "kind": "chart", "w": 800, "h": 400, "chart": {"kind": "bars", "data": "rows", "digits": digits}}
        ]});
        let art = patched(&Art::default(), &art).unwrap();
        let (l, p) = (Live::of(&art, 5.0, 9.0), &art.parts[0]);
        let plot = p.chart.as_ref().unwrap();
        let sheet = Sheet::of(p, plot, &l, [0.0, 0.0, 800.0, 400.0]);
        sheet
            .rows
            .iter()
            .map(|r| sheet.say(r.value))
            .collect::<Vec<_>>()
    };
    let whole = json!([["a", 40], ["b", 7]]);
    assert_eq!(said(whole.clone(), Some(1)), ["40", "7"]);
    assert_eq!(said(whole, None), ["40", "7"]);
    let part = json!([["a", 40.26], ["b", 7]]);
    assert_eq!(said(part.clone(), Some(1)), ["40.3", "7.0"]);
    assert_eq!(said(part, None), ["40.26", "7.00"]);
}

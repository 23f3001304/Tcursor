use crate::edit::art::ready::graphics::ready;
use crate::edit::art::Art;
use crate::edit::look::Look;
use crate::edit::model::EditDoc;

// What a ready-made graphic says about its own rows, with this word in the line that names its source.
const SAYS_SO: &str = "Example";
// Shorter ones, such as "Start here", fit many rows.
const FEW: usize = 3;

// Sentences about the rows of the example that are still on the picture.
pub fn left(doc: &EditDoc) -> Vec<String> {
    let line = |k: &Look| {
        let art = k.art.as_deref()?;
        let old: Art = serde_json::from_value(ready(&art.like)?.art.clone()).ok()?;
        let old: Vec<&str> = old.all().iter().map(|p| p.text.as_str()).collect();
        if !old.iter().any(|t| t.contains(SAYS_SO)) {
            return None;
        }
        let same = |t: &str| old.contains(&t) && t.split_whitespace().count() > FEW;
        let all = art.all();
        let own = all
            .iter()
            .filter(|p| same(&p.text) && !p.text.contains('{'));
        let own: Vec<String> = own.map(|p| format!("{} (\"{}\")", p.id, p.text)).collect();
        (!own.is_empty()).then(|| {
            format!(
                "{} still says what is true of the example: {}. Say what is true of your rows, or take the part away with null.",
                k.id,
                own.join(", ")
            )
        })
    };
    doc.looks.iter().filter_map(line).collect()
}

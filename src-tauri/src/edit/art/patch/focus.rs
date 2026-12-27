use crate::edit::art::part::chart::Plot;
use crate::edit::art::part::Part;
use crate::edit::art::Art;
use std::collections::HashSet;

fn names(art: &Art) -> HashSet<(String, String)> {
    let charts = art.all();
    let charts = charts.iter().filter_map(|p| p.chart.as_ref());
    let one = |c: &Plot| {
        let of = c.data.clone();
        c.focus
            .iter()
            .map(move |f| (of.clone(), f.clone()))
            .collect::<Vec<_>>()
    };
    charts.flat_map(one).collect()
}

// Another table may no longer have the row that a chart held up. A name from before is then left out, and only a
// name that the change itself brings is a mistake.
pub fn forget(art: &mut Art, old: &Art) {
    let old = names(old);
    // A chart that names no table shows the first one.
    let first = art.data.values().next().map(|rows| (String::new(), rows));
    let all = art.data.iter().map(|(of, rows)| (of.clone(), rows));
    let known: HashSet<(String, String)> = all
        .chain(first)
        .flat_map(|(of, rows)| rows.iter().map(move |r| (of.clone(), r.name.clone())))
        .collect();
    fn each(parts: &mut [Part], keep: &dyn Fn(&str, &str) -> bool) {
        for p in parts {
            if let Some(c) = p.chart.as_mut() {
                let of = c.data.clone();
                c.focus.retain(|f| keep(&of, f));
            }
            each(&mut p.parts, keep);
        }
    }
    each(&mut art.parts, &|of, name| {
        let one = (of.to_string(), name.to_string());
        known.contains(&one) || !old.contains(&one)
    });
}

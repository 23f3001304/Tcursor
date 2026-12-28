use crate::edit::art::{Art, MAX_ALL};

// How many drawings may lie in each other below the first one.
const MAX_INNER: usize = 3;

fn layers(art: &Art) -> usize {
    let own = art.all().into_iter().filter_map(|p| p.art.as_deref());
    own.map(|a| 1 + layers(a)).max().unwrap_or(0)
}

// The drawings in a drawing count as one with it.
pub fn nested(art: &Art) -> Result<(), String> {
    if layers(art) > MAX_INNER {
        return Err(format!(
            "graphics lie more than {MAX_INNER} deep in each other"
        ));
    }
    let many: usize = art.whole().iter().map(|a| a.all().len()).sum();
    if many > MAX_ALL {
        return Err(format!("it has {many} parts, and {MAX_ALL} is the most"));
    }
    Ok(())
}

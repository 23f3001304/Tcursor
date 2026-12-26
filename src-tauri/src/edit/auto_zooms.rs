use crate::edit::model::{EditDoc, Zoom};
use crate::edit::ops::region::dur_bound;
use crate::edit::seed::{output_shift, regions_on_output_clock, zooms_from_regions};
use crate::events::model::EventLog;
use crate::events::track::typing::TypingLog;
use crate::session::paths::ProjectPaths;

pub fn click_zooms(paths: &ProjectPaths, doc: &EditDoc) -> Vec<Zoom> {
    let Ok(log) = EventLog::load(&paths.events()) else {
        return Vec::new();
    };
    let zoom = &doc.settings.zoom;
    let mut regions = crate::export::camera::autozoom::generate(
        &log.events,
        &log.screen,
        &zoom.to_zoom_config(),
        &TypingLog::load(&paths.typing()).ms,
        zoom.smart_hold,
    );
    regions_on_output_clock(&mut regions, output_shift(paths));
    let dur = dur_bound(doc);
    regions
        .retain(|r| r.end_ms.min(dur).saturating_sub(r.start_ms) >= r.zoom_in_ms + r.zoom_out_ms);

    let mut after = doc.clone();
    crate::edit::ops::motion::add_zooms(&mut after, zooms_from_regions(&regions));
    after.zooms.split_off(doc.zooms.len())
}

#[cfg(test)]
#[path = "auto_zooms_tests.rs"]
mod tests;

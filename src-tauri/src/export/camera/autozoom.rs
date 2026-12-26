use crate::events::model::{EventKind, MouseEvent, ScreenInfo};
use crate::export::coordmap::to_frame;
use crate::export::types::{ZoomConfig, ZoomRegion};

fn extend_hold(start: u32, acts: &[u32], idle_ms: u32) -> u32 {
    let mut last = start;
    for &t in acts {
        if t < last {
            continue;
        }
        if t.saturating_sub(last) <= idle_ms {
            last = t;
        } else {
            break;
        }
    }
    last
}

pub fn generate(
    events: &[MouseEvent],
    screen: &ScreenInfo,
    cfg: &ZoomConfig,
    typing: &[u32],
    smart: bool,
) -> Vec<ZoomRegion> {
    let downs: Vec<&MouseEvent> = events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Down))
        .collect();
    let need = cfg.clicks_to_trigger.max(1) as usize;
    let mut regions: Vec<ZoomRegion> = Vec::new();
    let mut i = 0;
    while i < downs.len() {
        if i + need <= downs.len()
            && downs[i + need - 1].t.saturating_sub(downs[i].t) <= cfg.merge_window_ms
        {
            let first = downs[i];
            let cluster_last = downs[i + need - 1].t;
            let mut acts: Vec<u32> = downs[i + need..].iter().map(|d| d.t).collect();
            if smart {
                acts.extend(typing.iter().copied());
            }
            acts.retain(|&t| t >= cluster_last);
            acts.sort_unstable();
            let last_t = extend_hold(cluster_last, &acts, cfg.idle_release_ms);
            let mut j = i + need;
            while j < downs.len() && downs[j].t <= last_t {
                j += 1;
            }
            i = j;
            let end_ms = last_t + cfg.idle_release_ms + cfg.zoom_out_ms;
            if let Some(prev) = regions.last_mut() {
                if first.t < prev.end_ms + cfg.zoom_in_ms + cfg.zoom_out_ms {
                    prev.end_ms = end_ms;
                    continue;
                }
            }
            regions.push(ZoomRegion {
                start_ms: first.t,
                end_ms,
                zoom_in_ms: cfg.zoom_in_ms,
                zoom_out_ms: cfg.zoom_out_ms,
                target_scale: cfg.target_scale,
                anchor: to_frame(screen, first.x, first.y),
                easing: cfg.easing,
                easing_out: cfg.easing,
                layer: 0,
                cam_action: None,
                follow_cursor: false,
            });
        } else {
            i += 1;
        }
    }
    regions
}

#[cfg(test)]
#[path = "autozoom_tests.rs"]
mod tests;

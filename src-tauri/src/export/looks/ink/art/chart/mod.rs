mod bars;
mod kit;
mod lines;
mod scale;
mod whole;

use super::live::Live;
use super::places::Frame;
use crate::edit::art::part::chart::Chart;
use crate::edit::art::part::Part;
use crate::export::looks::ink::pen::Pen;
use kit::Sheet;

pub fn draw(pen: &mut Pen, p: &Part, l: &Live, at: Frame) {
    let Some(plot) = &p.chart else { return };
    // INVARIANT: a moving page is drawn twice, and two different numbers would lie over each other.
    let l = &l.still();
    let s = Sheet::of(p, plot, l, at);
    if s.rows.is_empty() || at[2] < 1.0 || at[3] < 1.0 {
        return;
    }
    let one = s.rows.iter().all(|r| r.columns() < 2);
    match plot.kind {
        Chart::Bars | Chart::Lollipop => bars::across(pen, &s),
        Chart::Race if one => bars::across(pen, &s),
        Chart::Race => bars::race::race(pen, &s),
        Chart::Columns => bars::up::up(pen, &s),
        Chart::Funnel => bars::funnel::funnel(pen, &s),
        Chart::Stacked => bars::stacked::stacked(pen, &s),
        Chart::Lines | Chart::Area => lines::lines(pen, &s),
        Chart::Slope => lines::slope::slope(pen, &s),
        Chart::Dots => lines::dots::dots(pen, &s),
        Chart::Heat => lines::heat::heat(pen, &s),
        Chart::Donut => whole::donut::donut(pen, &s),
        Chart::Gauge => whole::donut::gauge(pen, &s),
        Chart::Strip => whole::strip::strip(pen, &s),
        Chart::Waffle => whole::count::waffle(pen, &s),
        Chart::People => whole::count::people(pen, &s),
    }
}

use crate::ai::context::items::{ItemKind, Items};
use crate::ai::plan::schema::{AiProposal, ProposalKind};

pub fn free(from: u32, to: u32, taken: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut pieces = vec![(from, to)];
    for &(s, e) in taken {
        pieces = pieces
            .into_iter()
            .flat_map(|(a, b)| {
                if e <= a || s >= b {
                    vec![(a, b)]
                } else {
                    vec![(a, s.max(a)), (e.min(b), b)]
                }
            })
            .filter(|(a, b)| a < b)
            .collect();
    }
    pieces
}

pub fn longest(pieces: Vec<(u32, u32)>, min: u32) -> Option<(u32, u32)> {
    pieces
        .into_iter()
        .filter(|(a, b)| b - a >= min)
        .max_by_key(|(a, b)| (b - a, u32::MAX - a))
}

pub fn taken(items: &Items, kind: ItemKind, leave_out: &[&str]) -> Vec<(u32, u32)> {
    items
        .of_kind(kind)
        .filter(|i| !leave_out.contains(&i.handle.as_str()))
        .map(|i| (i.from, i.to))
        .collect()
}

pub fn shares_a_row(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Zoom | ItemKind::Layout | ItemKind::Cut | ItemKind::Speed
    )
}

pub fn drop_overlaps(sorted: Vec<AiProposal>) -> Vec<AiProposal> {
    let mut kept: Vec<AiProposal> = Vec::new();
    for p in sorted {
        let may_overlap = matches!(
            p.kind,
            ProposalKind::Text
                | ProposalKind::Blur
                | ProposalKind::Highlight
                | ProposalKind::Remove
                | ProposalKind::Change
        );
        let clash = |k: &AiProposal| {
            k.kind == p.kind
                && if may_overlap {
                    k.ops == p.ops
                } else {
                    p.at_ms < k.at_ms + k.dur_ms.max(1)
                }
        };
        if !kept.iter().any(clash) {
            kept.push(p);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_space_is_what_the_taken_spans_leave() {
        assert_eq!(free(0, 10, &[]), [(0, 10)]);
        assert_eq!(free(0, 10, &[(3, 5)]), [(0, 3), (5, 10)]);
        assert_eq!(free(0, 10, &[(8, 12), (0, 2)]), [(2, 8)]);
        assert!(free(3, 6, &[(0, 10)]).is_empty());
        assert_eq!(free(3, 6, &[(6, 9), (0, 3)]), [(3, 6)]);
    }

    #[test]
    fn the_longest_piece_wins_the_earlier_one_on_a_tie_and_scraps_do_not_count() {
        assert_eq!(longest(vec![(0, 3), (5, 10)], 1), Some((5, 10)));
        assert_eq!(longest(vec![(0, 3), (5, 8)], 1), Some((0, 3)));
        assert_eq!(longest(vec![(0, 3), (5, 8)], 4), None);
    }
}

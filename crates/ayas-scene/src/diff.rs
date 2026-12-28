//! Conservative incremental repaint calculation for display-list changes.

use crate::{DisplayList, Op, Rect};

/// Dirty rectangles and whether the caller should repaint the full viewport.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Damage {
    /// Merged rectangles that may need repainting.
    pub rects: Vec<Rect>,
    /// True when churn is too high for a sparse repaint to be worthwhile.
    pub full: bool,
}

impl Damage {
    /// Whether there is no damage.
    pub fn is_empty(&self) -> bool {
        !self.full && self.rects.is_empty()
    }
    /// Return the union of dirty rectangles, or `None` when there are none.
    pub fn union(&self) -> Option<Rect> {
        let mut iter = self.rects.iter().copied();
        let first = iter.next()?;
        Some(iter.fold(first, Rect::union))
    }
}

/// Compare lists and use the union of all damage for a full-repaint fallback.
pub fn diff(old: &DisplayList, new: &DisplayList) -> Damage {
    calculate(old, new, None)
}

/// Compare lists, using `viewport` as the single damage rectangle on full fallback.
pub fn diff_in(old: &DisplayList, new: &DisplayList, viewport: Rect) -> Damage {
    calculate(old, new, Some(viewport))
}

fn calculate(old: &DisplayList, new: &DisplayList, viewport: Option<Rect>) -> Damage {
    if old == new {
        return Damage::default();
    }
    let (start, old_end, new_end) = differing_range(&old.ops, &new.ops);
    let old_count = old_end.saturating_sub(start);
    let new_count = new_end.saturating_sub(start);
    let changed = old_count.max(new_count);
    let total = old.ops.len().max(new.ops.len());
    let mut rects = Vec::with_capacity(changed);
    for op in old.ops[start..old_end]
        .iter()
        .chain(new.ops[start..new_end].iter())
    {
        push_merged(&mut rects, op.bounds());
    }
    let too_many = changed > 8 || (total > 0 && changed * 2 > total);
    if too_many {
        return Damage {
            rects: vec![viewport.unwrap_or_else(|| union_rects(&rects))],
            full: true,
        };
    }
    Damage { rects, full: false }
}

fn differing_range(old: &[Op], new: &[Op]) -> (usize, usize, usize) {
    let mut start = 0;
    while start < old.len() && start < new.len() && old[start] == new[start] {
        start += 1;
    }
    let mut old_end = old.len();
    let mut new_end = new.len();
    while old_end > start && new_end > start && old[old_end - 1] == new[new_end - 1] {
        old_end -= 1;
        new_end -= 1;
    }
    (start, old_end, new_end)
}

fn push_merged(rects: &mut Vec<Rect>, mut incoming: Rect) {
    let mut index = 0;
    while index < rects.len() {
        if touches(incoming, rects[index]) {
            incoming = incoming.union(rects.remove(index));
            index = 0;
        } else {
            index += 1;
        }
    }
    rects.push(incoming);
}

fn touches(a: Rect, b: Rect) -> bool {
    a.x <= b.right() && b.x <= a.right() && a.y <= b.bottom() && b.y <= a.bottom()
}

fn union_rects(rects: &[Rect]) -> Rect {
    let Some(first) = rects.first().copied() else {
        return Rect::default();
    };
    rects.iter().copied().skip(1).fold(first, Rect::union)
}

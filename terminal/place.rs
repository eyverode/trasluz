//! Which pane is next to another one.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Left,
    Right,
    Up,
    Down,
}

/// x, y, width, height
pub type Area = (f32, f32, f32, f32);

/// The closest one on that side, and of those as close, the one that shares more edge.
pub fn beside(from: Area, others: &[Area], way: Way) -> Option<usize> {
    let shared = |a: f32, a_size: f32, b: f32, b_size: f32| (a + a_size).min(b + b_size) - a.max(b);
    others
        .iter()
        .enumerate()
        .filter_map(|(at, to)| {
            let (gap, edge) = match way {
                Way::Left => (from.0 - (to.0 + to.2), shared(from.1, from.3, to.1, to.3)),
                Way::Right => (to.0 - (from.0 + from.2), shared(from.1, from.3, to.1, to.3)),
                Way::Up => (from.1 - (to.1 + to.3), shared(from.0, from.2, to.0, to.2)),
                Way::Down => (to.1 - (from.1 + from.3), shared(from.0, from.2, to.0, to.2)),
            };
            (gap > -1.0 && edge > 0.0).then_some((at, gap, edge))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1).then(b.2.total_cmp(&a.2)))
        .map(|(at, ..)| at)
}

#[test]
fn the_pane_beside() {
    // One on the left, and two on the right, the lower one taller.
    let panes = [
        (0.0, 0.0, 100.0, 100.0),
        (101.0, 0.0, 100.0, 40.0),
        (101.0, 41.0, 100.0, 59.0),
    ];
    assert_eq!(beside(panes[0], &panes[1..], Way::Right), Some(1));
    assert_eq!(beside(panes[0], &panes[1..], Way::Left), None);
    assert_eq!(beside(panes[1], &[panes[0], panes[2]], Way::Down), Some(1));
    assert_eq!(beside(panes[2], &[panes[0], panes[1]], Way::Left), Some(0));
    assert_eq!(beside(panes[2], &[panes[0], panes[1]], Way::Up), Some(1));
}

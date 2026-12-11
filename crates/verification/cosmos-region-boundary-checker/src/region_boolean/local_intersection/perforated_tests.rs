use super::{DirectedFragment, PublishedRegion, TOKEN, assert_same, general, publish_integer_contours, rect, release, specialized};

fn polygon(points: &[[i32; 2]]) -> Vec<DirectedFragment> {
    points.iter().zip(points.iter().cycle().skip(1)).map(|(&start, &end)| DirectedFragment::Segment { start, end }).collect()
}

fn box_([[x, y], [u, v]]: [[i32; 2]; 2], hole: bool) -> Vec<DirectedFragment> {
    let corners = [[x, y], [u, y], [u, v], [x, v]];
    if hole { polygon(&[corners[0], corners[3], corners[2], corners[1]]) } else { polygon(&corners) }
}

fn plate(frame: [[i32; 2]; 2], near: Vec<DirectedFragment>, away_y: i32) -> PublishedRegion {
    let contours = [box_(frame, false), near].into_iter().chain((0..32).map(|i| {
        box_([[23 + 3*i, away_y], [25 + 3*i, away_y+2]], true)
    })).collect::<Vec<_>>();
    let refs = contours.iter().map(Vec::as_slice).collect::<Vec<_>>();
    publish_integer_contours(&refs, None, TOKEN, 0).unwrap()
}

#[test]
fn local_intersection_perforated_keeps_enclosed_hole_and_window_inside_hole() {
    // 窄矩形孔位于各小窗交叠区，另有一排孔检验取窗上限。
    let board = plate([[-15, -9], [170, 150]], box_([[46, 61], [59, 92]], true), 24);
    assert_eq!(board.point_count(), board.edge_count());
    let enclosing = release(rect(41, 54, 65, 98));
    let matching = release(rect(46, 61, 59, 92));
    let contained = release(rect(49, 67, 53, 86));
    let touching = release(rect(37, 66, 46, 87));
    let material = release(rect(73, 61, 82, 81));
    for (window, expected) in [(&enclosing, 8), (&matching, 0), (&contained, 0), (&touching, 4), (&material, 4)] {
        for pair in [[&board, window], [window, &board]] {
            let result = specialized(pair, true);
            assert_eq!(result.edge_count(), expected);
            assert_same(&result, &general(pair));
        }
    }
    let many = release(rect(10, 20, 130, 30));
    for pair in [[&board, &many], [&many, &board]] {
        assert_same(&specialized(pair, false), &general(pair));
    }
}

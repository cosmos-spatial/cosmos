#[path = "../overlap_support/mod.rs"]
#[allow(dead_code)]
pub mod overlap;

use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::*;
use overlap::segment::{
    checked,
    common::{Input, view},
};

pub use overlap::segment::{Scalar, r};

#[derive(Clone, Copy)]
pub struct Spec {
    coefficients: [(i32, u32); 3],
    endpoints: [[Scalar; 2]; 2],
    direction: Option<ArcDirection>,
}

pub fn line(coefficients: [i32; 3], from: [i32; 2], to: [i32; 2]) -> Spec {
    rational_line(coefficients.map(|value| (value, 1)), from, to)
}

pub fn rational_line(coefficients: [(i32, u32); 3], from: [i32; 2], to: [i32; 2]) -> Spec {
    line_points(coefficients, p(from), p(to))
}

pub fn line_points(coefficients: [(i32, u32); 3], from: [Scalar; 2], to: [Scalar; 2]) -> Spec {
    Spec {
        coefficients,
        endpoints: [from, to],
        direction: None,
    }
}

pub fn arc(
    center_and_squared_radius: [i32; 3],
    from: [i32; 2],
    to: [i32; 2],
    direction: ArcDirection,
) -> Spec {
    arc_points(center_and_squared_radius.map(|value| (value, 1)), p(from), p(to), direction)
}

pub fn arc_points(
    center_and_squared_radius: [(i32, u32); 3],
    from: [Scalar; 2],
    to: [Scalar; 2],
    direction: ArcDirection,
) -> Spec {
    Spec {
        coefficients: center_and_squared_radius,
        endpoints: [from, to],
        direction: Some(direction),
    }
}

pub fn p(coords: [i32; 2]) -> [Scalar; 2] {
    coords.map(|x| r(x, 1))
}

pub fn fragments<const N: usize, T>(
    specs: [Spec; N],
    run: impl FnOnce([PrimitiveFragment<'_, '_, '_>; N]) -> T,
) -> T {
    let mut carriers = specs.map(|spec| spec.coefficients.map(|(n, d)| Input::small(n, d)));
    let mut centers = specs.map(|spec| {
        spec.endpoints
            .map(|p| p.map(|s| Input::small(s.center.0, s.center.1)))
    });
    let mut radicals = specs.map(|spec| {
        spec.endpoints.map(|p| {
            p.map(|s| {
                let (n, d) = s.radical.map(|(_, b)| b).unwrap_or((0, 1));
                Input::small(n, d)
            })
        })
    });
    let coefficients = carriers
        .each_mut()
        .map(|values| values.each_mut().map(Input::view));
    let centers = centers
        .each_mut()
        .map(|points| points.each_mut().map(|p| p.each_mut().map(Input::view)));
    let radicals = radicals
        .each_mut()
        .map(|points| points.each_mut().map(|p| p.each_mut().map(Input::view)));
    let values: [_; N] = core::array::from_fn(|i| {
        core::array::from_fn::<_, 2, _>(|j| {
            core::array::from_fn::<_, 2, _>(|k| {
                checked(
                    &centers[i][j][k],
                    &radicals[i][j][k],
                    specs[i].endpoints[j][k],
                )
            })
        })
    });
    run(core::array::from_fn(|i| {
        let [a, b, c] = &coefficients[i];
        let endpoints = values[i].each_ref().map(|[x, y]| PointInput { x, y });
        match specs[i].direction {
            Some(direction) => PrimitiveFragment::Arc {
                circle: RationalCircleInput {
                    h: a,
                    k: b,
                    radius_squared: c,
                },
                endpoints,
                direction,
            },
            None => PrimitiveFragment::Segment {
                line: RationalLineInput { a, b, c },
                endpoints,
            },
        }
    }))
}

pub fn each_open<'a, 'n, 'd, const N: usize>(
    fragments: &'a [PrimitiveFragment<'a, 'n, 'd>; N],
) -> [ContourInput<'a, 'n, 'd>; N] {
    core::array::from_fn(|i| ContourInput {
        fragments: &fragments[i..i + 1],
        closure: ContourClosure::Open,
    })
}

pub fn merge(
    contours: &[ContourInput<'_, '_, '_>],
    pairs: &[EventCandidatePair],
    check: impl FnOnce(&EventMerge<'_, '_, '_, '_, '_>),
) {
    run(
        contours,
        pairs,
        Limits::default(),
        CancellationToken::empty(),
        check,
    )
    .unwrap();
}

#[derive(Default)]
pub struct Limits {
    pub amplitudes: Option<usize>,
    pub work: Option<usize>,
    pub point_records: Option<usize>,
    pub edge_records: Option<usize>,
}

pub fn run(
    contours: &[ContourInput<'_, '_, '_>],
    pairs: &[EventCandidatePair],
    limits: Limits,
    cancel: CancellationToken<'_>,
    check: impl FnOnce(&EventMerge<'_, '_, '_, '_, '_>),
) -> Result<()> {
    let n = contours.iter().map(|c| c.fragments.len()).sum();
    let cap = event_merge_capacity(n, pairs.len(), 12, 12).unwrap();
    let mut workspace = vec![u32::MAX; limits.work.unwrap_or(cap.workspace_layout().capacity())];
    let mut cuts = vec![EventCutSlot::default(); cap.cut_slots()];
    let mut sources = vec![EventSource::default(); cap.source_slots()];
    let mut order = vec![usize::MAX; cap.order_slots()];
    let mut edges = vec![EventEdge::default(); cap.edge_slots()];
    let mut point_sources = vec![PointCoverageSlot::default(); limits.point_records.unwrap_or(64)];
    let mut edge_sources = vec![EdgeCoverageSlot::default(); limits.edge_records.unwrap_or(64)];
    let mut amplitudes = vec![
        u32::MAX;
        limits
            .amplitudes
            .unwrap_or(cap.pair_amplitudes_layout().capacity())
    ];
    let mut points: Vec<_> = (0..cap.point_slots())
        .map(|_| EventPointSlot::default())
        .collect();
    let result = merge_fragment_events(
        contours,
        pairs,
        EventMergeStorage {
            sources: &mut sources,
            points: &mut points,
            order: &mut order,
            cuts: &mut cuts,
            edges: &mut edges,
            point_sources: &mut point_sources,
            edge_sources: &mut edge_sources,
            workspace: &mut workspace,
            pair_amplitudes: &mut amplitudes,
        },
        &cap,
        cancel,
    )?;
    // 活结果读取时，比较工作区和切分描述已可以重借。
    workspace.fill(0);
    cuts.fill(EventCutSlot::default());
    check(&result);
    Ok(())
}

pub fn assert_vertex(result: &EventMerge<'_, '_, '_, '_, '_>, index: usize, expected: [Scalar; 2]) {
    let actual = result.point(index).unwrap();
    match actual {
        FragmentIntersectionPoint::Input(point) => overlap::assert_point(point, expected),
        FragmentIntersectionPoint::Constructed(point) => {
            let x = view(point.x());
            let y = view(point.y());
            overlap::assert_point(PointInput { x: &x, y: &y }, expected);
        }
    }
}

pub fn point_sources(
    result: &EventMerge<'_, '_, '_, '_, '_>,
    point: usize,
) -> Vec<(usize, PointPosition)> {
    let mut sources: Vec<_> = result.point_sources(point).unwrap().collect();
    sources.sort_by_key(|(source, _)| *source);
    sources
}

pub fn coverage(
    result: &EventMerge<'_, '_, '_, '_, '_>,
    from: usize,
    to: usize,
    carrier_source: usize,
) -> Vec<(usize, SourceDirection)> {
    let matches: Vec<_> = (0..result.edge_count())
        .filter(|&i| {
            let edge = result.edge(i).unwrap();
            edge.endpoints() == [from, to] && edge.carrier_source() == carrier_source
        })
        .collect();
    assert_eq!(matches.len(), 1, "每条预期开边须对应一个几何记录");
    let mut sources: Vec<_> = result.edge_sources(matches[0]).unwrap().collect();
    sources.sort_by_key(|(source, _)| *source);
    sources
}

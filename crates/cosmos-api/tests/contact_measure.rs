#![forbid(unsafe_code)]

use cosmos_api::{
    CancellationState, Disk, ErrorCode, ErrorStage, Point, RawPoint32, difference, union_disks,
};
use cosmos_api::{CancellationToken, MeasureUnit, Region, intersect_ordinary};

fn strip(x: i32, u: i32) -> Region { Region::rectangle([x, 0], [u, 6]).unwrap() }

#[test]
fn contact_length_survives_after_report_and_both_inputs_drop() {
    let a = strip(0, 5);
    let b = strip(5, 12);
    let report = intersect_ordinary(&a, &b).unwrap();
    let (length, cost) = report.contact_curves().measure_length_with_cost(32, CancellationToken::empty())
        .expect("共边长度应为六纳米");
    assert_eq!(cost.edge_count, 1);
    drop((report, a, b));
    let value = length.length().unwrap();
    assert_eq!(value.unit, MeasureUnit::Nanometre);
    assert_eq!(value.lower_numerator, value.upper_numerator);
    let n = value.lower_numerator.iter().rev().fold(0u128, |n, &word| n << 32 | u128::from(word));
    assert_eq!(n, 6u128 << value.fraction_bits);
}

#[test]
fn shared_circular_hole_counts_its_support_once_without_orientation() {
    let hole = union_disks(&[Disk {
        center: Point::try_from_i32(RawPoint32::new(0, 0)).unwrap(), diameter_nm: 6,
    }]).unwrap();
    let shell = Region::rectangle([-8, -8], [8, 8]).unwrap();
    let frame = difference(&shell, &hole).unwrap();
    let reference = hole.boundary().unwrap().measure_length(32).unwrap();
    for (a, b) in [(&frame, &hole), (&hole, &frame)] {
        let report = intersect_ordinary(a, b).unwrap();
        let (_, curves, _) = report.into_parts();
        let (length, cost) = curves.measure_length_with_cost(32, CancellationToken::empty()).unwrap();
        assert_eq!(cost.edge_count, curves.curve_count());
        assert!(cost.edge_count >= 2);
        assert_eq!(cost.full_circle_walk_count, 0);
        let q = length.length().unwrap();
        let r = reference.length().unwrap();
        let n = |words: &[u32]| {
            assert!(words.len() <= 4);
            words.iter().rev().fold(0u128, |v, &w| v << 32 | u128::from(w))
        };
        assert_eq!((q.unit, q.requested_width_bits), (MeasureUnit::Nanometre, 32));
        assert_eq!(q.fraction_bits, r.fraction_bits);
        let (lo, hi) = (n(q.lower_numerator), n(q.upper_numerator));
        assert!(lo <= n(r.upper_numerator) && hi >= n(r.lower_numerator));
        assert!(lo <= hi && hi - lo <= 1u128 << (q.fraction_bits - 32));
        // 两界都落在 6π 所在的同一格内。
        assert_eq!([lo, hi].map(|x| x >> (q.fraction_bits - 32)), [80_958_226_227; 2]);
    }
}

#[test]
fn point_contact_and_area_have_no_remaining_length_and_accept_cancellation() {
    let a = strip(0, 4);
    let corner = Region::rectangle([4, 6], [7, 10]).unwrap();
    let disjoint = strip(8, 10);
    for (b, points) in [(&corner, 1), (&a, 0), (&disjoint, 0)] {
        let report = intersect_ordinary(&a, b).unwrap();
        assert_eq!(report.isolated_points().point_count(), points);
        let curves = report.contact_curves();
        assert_eq!(curves.curve_count(), 0);
        let length = curves.measure_length(128).unwrap();
        let zero = length.length().unwrap();
        assert!(zero.lower_numerator.is_empty() && zero.upper_numerator.is_empty());
        let state = CancellationState::new();
        state.request_cancel();
        let error = curves.measure_length_with_cancel(32, state.token()).err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn off_center_chord_keeps_the_selected_arc_and_its_complement_distinct() {
    let disk = union_disks(&[Disk {
        center: Point::try_from_i32(RawPoint32::new(0, 0)).unwrap(), diameter_nm: 4,
    }]).unwrap();
    // x=1 在半径二的圆上切出扫角 2π/3 和 4π/3，共弧长为 4π/3 和 8π/3。
    for (x, u, at_32) in [(1, 4, 17_990_716_939u128), (-4, 1, 35_981_433_878)] {
        let clip = Region::rectangle([x, -4], [u, 4]).unwrap();
        let outside = difference(&clip, &disk).unwrap();
        let report = intersect_ordinary(&disk, &outside).unwrap();
        let length = report.contact_curves().measure_length(32).unwrap();
        let q = length.length().unwrap();
        for words in [q.lower_numerator, q.upper_numerator] {
            assert!(words.len() <= 4);
            let n = words.iter().rev().fold(0u128, |n, &w| (n << 32) | u128::from(w));
            assert_eq!(n >> (q.fraction_bits - 32), at_32);
        }
    }
}

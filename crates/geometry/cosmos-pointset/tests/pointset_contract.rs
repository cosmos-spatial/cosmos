use cosmos_foundation::{CancellationState, Error, ErrorCode, ErrorStage};
use cosmos_pointset::*;

fn coordinates(point: Point) -> (i32, i32) {
    (point.x(), point.y())
}

#[test]
fn canonical_both_widths_and_self_owned_result() {
    let expected = [
        (-1_000_000_000, -1_000_000_000),
        (-7, -2),
        (-7, 3),
        (0, -4),
        (1_000_000_000, 1_000_000_000),
    ];
    let result = {
        let raw = [
            RawPoint32::new(-7, 3),
            RawPoint32::new(1_000_000_000, 1_000_000_000),
            RawPoint32::new(-7, -2),
            RawPoint32::new(-7, 3),
            RawPoint32::new(-1_000_000_000, -1_000_000_000),
            RawPoint32::new(0, -4),
        ];
        let preserved = raw;
        let wide = raw.map(|point| RawPoint64::new(i64::from(point.x()), i64::from(point.y())));
        let wide_before = wide;
        let narrow = create_point_set_i32(&raw).unwrap();
        let full = create_point_set_i64(&wide).unwrap();
        assert_eq!(raw, preserved);
        assert_eq!(wide, wide_before);
        assert!(narrow.iter().map(coordinates).eq(expected));
        assert!(full.iter().map(coordinates).eq(expected));
        full.try_clone().unwrap()
    };
    assert_eq!(result.len(), 5);
    assert_eq!(coordinates(result.get(0i32).unwrap()), expected[0]);
    assert_eq!(coordinates(result.get(1i64).unwrap()), expected[1]);
    assert_eq!(coordinates(result.get(2u32).unwrap()), expected[2]);
    assert_eq!(coordinates(result.get(4u64).unwrap()), expected[4]);
    let mut iterator = result.iter();
    assert_eq!(coordinates(iterator.next().unwrap()), expected[0]);
    assert!(
        iterator
            .clone()
            .map(coordinates)
            .eq(expected[1..].iter().copied())
    );
    assert!(iterator.map(coordinates).eq(expected[1..].iter().copied()));
    let value = result.get(3).unwrap();
    drop(result);
    assert_eq!(coordinates(value), expected[3]);
}

#[test]
fn pointset_reports_exact_signed_values_and_indices() {
    let first = [
        RawPoint64::new(1, 2),
        RawPoint64::new(i64::MIN, i64::MAX),
        RawPoint64::new(-1_000_000_001, 0),
    ];
    let coordinates_error = create_point_set_i64(&first).err().unwrap();
    assert_eq!(
        coordinates_error,
        Error {
            code: ErrorCode::CoordinateOutOfRange,
            stage: Some(ErrorStage::InputValidation),
            input_index: Some(1),
        }
    );
    let narrow = [
        RawPoint32::new(-2, 1_000_000_001),
        RawPoint32::new(i32::MIN, 0),
    ];
    assert_eq!(
        create_point_set_i32(&narrow).err().unwrap().input_index,
        Some(0)
    );

    let one_point = Point::try_from_i64(RawPoint64::new(i64::MIN, i64::MAX))
        .err()
        .unwrap();
    assert_eq!(one_point.code, ErrorCode::CoordinateOutOfRange);
    assert_eq!(one_point.stage, Some(ErrorStage::InputValidation));
    assert_eq!(one_point.input_index, None);
    assert_eq!(
        coordinates(Point::try_from_i32(RawPoint32::new(-1_000_000_000, 1_000_000_000)).unwrap()),
        (-1_000_000_000, 1_000_000_000)
    );

    let result = create_point_set_i32(&[RawPoint32::new(15, 7)]).unwrap();
    for error in [
        result.get(i32::MIN).err().unwrap(),
        result.get(i64::MIN).err().unwrap(),
        result.get(1u32).err().unwrap(),
        result.get(u64::MAX).err().unwrap(),
    ] {
        assert_eq!(error, Error::new(ErrorCode::ResultIndexOutOfRange));
    }
    assert_eq!(coordinates(result.get(0).unwrap()), (15, 7));
}

#[test]
fn empty_success_and_precancel_preserve_distinct_outcomes() {
    assert_eq!(coordinates(Point::default()), (0, 0));
    assert_eq!(RawPoint32::default(), RawPoint32::new(0, 0));
    assert_eq!(RawPoint64::default(), RawPoint64::new(0, 0));
    for empty in [
        PointSet::default(),
        create_point_set_i32(&[]).unwrap(),
        create_point_set_i64(&[]).unwrap(),
    ] {
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.iter().count(), 0);
        assert!(empty.try_clone().unwrap().is_empty());
        assert_eq!(
            empty.get(0u64).err().unwrap(),
            Error::new(ErrorCode::ResultIndexOutOfRange)
        );
    }

    let cancel = CancellationState::new();
    cancel.request_cancel();
    for error in [
        create_point_set_i32_with_cancellation(&[], &cancel)
            .err()
            .unwrap(),
        create_point_set_i64_with_cancellation(&[RawPoint64::new(i64::MAX, i64::MAX)], &cancel)
            .err()
            .unwrap(),
    ] {
        assert_eq!(
            error,
            Error {
                code: ErrorCode::Cancelled,
                stage: Some(ErrorStage::InputValidation),
                input_index: None
            }
        );
    }
    let fresh = CancellationState::new();
    assert_eq!(
        create_point_set_i32_with_cancellation(&[RawPoint32::new(1, 2)], &fresh)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        create_point_set_i64_with_cancellation(&[RawPoint64::new(2, 1)], &fresh)
            .unwrap()
            .len(),
        1
    );
}

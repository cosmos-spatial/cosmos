use std::time::Instant;

use cosmos_foundation::{CancellationState, ErrorCode, ErrorStage};
use cosmos_pointset::{
    RawPoint32, RawPoint64, create_point_set_i32, create_point_set_i64,
    create_point_set_i64_with_cancellation,
};

fn expected(id: usize) -> (i32, i32) {
    (
        i32::try_from(id / 13).unwrap() - 200_000,
        i32::try_from(id % 13).unwrap() - 6,
    )
}

#[test]
#[ignore = "具名 Release 规模验收，单次运行约需 440 MB 受控动态工作集"]
fn pointset_production_entry_500k_10m_and_refuses_above_cap() {
    let raw: Vec<_> = (0usize..500_000)
        .map(|index| {
            let (x, y) = expected((index * 70_001 + 24) % 250_000);
            RawPoint32::new(x, y)
        })
        .collect();
    let start = Instant::now();
    let small = create_point_set_i32(&raw).unwrap();
    let elapsed = start.elapsed();
    assert_eq!(small.len(), 250_000);
    assert!(
        small
            .iter()
            .enumerate()
            .all(|(id, point)| (point.x(), point.y()) == expected(id))
    );
    println!("500,000 条 i32 记录，250,000 个有效点，入口耗时 {elapsed:?}");
    drop((small, raw));

    let mut raw = Vec::with_capacity(10_000_001);
    for index in 0usize..10_000_000 {
        let (x, y) = expected((index * 700_001 + 27) % 5_000_000);
        raw.push(RawPoint64::new(i64::from(x), i64::from(y)));
    }
    let start = Instant::now();
    let large = create_point_set_i64(&raw).unwrap();
    let elapsed = start.elapsed();
    assert_eq!(large.len(), 5_000_000);
    assert!(
        large
            .iter()
            .enumerate()
            .all(|(id, point)| (point.x(), point.y()) == expected(id))
    );
    println!("10,000,000 条 i64 记录，5,000,000 个有效点，入口耗时 {elapsed:?}");
    drop(large);

    raw.push(RawPoint64::default());
    raw[0] = RawPoint64::new(i64::MIN, 0);
    let too_many = create_point_set_i64(&raw).err().unwrap();
    assert_eq!(too_many.code, ErrorCode::InputSizeExceeded);
    assert_eq!(too_many.stage, Some(ErrorStage::InputValidation));
    assert_eq!(too_many.input_index, None);
    let cancel = CancellationState::new();
    cancel.request_cancel();
    let pre_cancel = create_point_set_i64_with_cancellation(&raw, &cancel)
        .err()
        .unwrap();
    assert_eq!(pre_cancel.code, ErrorCode::Cancelled);
    assert_eq!(pre_cancel.stage, Some(ErrorStage::InputValidation));
}

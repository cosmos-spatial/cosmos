use cosmos_api::{CancellationState, Disk, DiskContactKind::*, ErrorCode, ErrorStage, Point, RawPoint32,
    RegionIntersectionDimension, disk_contacts, disk_contacts_with_cancel};

fn disk(x: i32, y: i32, diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

#[test]
fn disk_contacts_exact_classes_and_original_positions() {
    let centered = disk(0, 0, 5);
    let small = disk(2, 0, 1);
    for (other, expected) in [
        (disk(5, 0, 5), ExternalTangent), (disk(4, 0, 5), Crossing),
        (small, FirstContainsSecondTangent), (disk(-2, 0, 9), SecondContainsFirstTangent),
        (disk(0, 0, 1), FirstContainsSecond), (disk(0, 0, 9), SecondContainsFirst),
        (centered, Coincident),
    ] {
        let contacts = disk_contacts(&[centered, disk(0, 0, 0), other]).unwrap();
        let hit = contacts.get(0).unwrap();
        assert_eq!(hit.indices, [0, 2]);
        assert_eq!(hit.kind, expected);
        assert_eq!(hit.dimension(), if expected == ExternalTangent { RegionIntersectionDimension::Point }
            else { RegionIntersectionDimension::Area });
        assert_eq!(contacts.iter().collect::<Vec<_>>(), [hit]);
        assert!(contacts.get(1).is_none());
        assert!(contacts.get(usize::MAX).is_none());
    }
    let false_positive = disk_contacts(&[centered, disk(5, 5, 5)]).unwrap();
    assert!(false_positive.is_empty());
    assert_eq!(false_positive.cost().closed_box_pairs, 1);

    let extremes = [disk(-1_000_000_000, 1_000_000_000, u32::MAX), disk(1_000_000_000, -1_000_000_000, u32::MAX)];
    assert_eq!(disk_contacts(&extremes).unwrap().get(0).unwrap().kind, Crossing);
    assert!(disk_contacts(&[]).unwrap().is_empty());
    assert!(disk_contacts(&[disk(0, 0, 0); 100]).unwrap().is_empty());
    let state = CancellationState::new();
    state.request_cancel();
    let error = disk_contacts_with_cancel(&[], state.token()).err().unwrap();
    assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation), None));
}

#[test]
fn disk_contacts_closed_box_count_and_all_pairs_oracle() {
    let input: Vec<_> = (0..240).map(|ordinal| {
        let x = (ordinal * 73) % 37 - 18;
        let y = (ordinal * 131) % 37 - 18;
        disk(x, y, ((ordinal * 11) % 21) as u32)
    }).collect();
    let mut expected = Vec::new();
    let mut boxes = 0;
    for (i, first) in input.iter().enumerate() {
        for (j, second) in input.iter().enumerate().skip(i + 1) {
            if first.diameter_nm == 0 || second.diameter_nm == 0 { continue; }
            // 合成小整数可用倍坐标的有理半径及各轴双端直接检查。
            let [x1, y1, d1] = [2 * first.center.x(), 2 * first.center.y(), first.diameter_nm as i32];
            let [x2, y2, d2] = [2 * second.center.x(), 2 * second.center.y(), second.diameter_nm as i32];
            boxes += u64::from((x1 - d1).max(x2 - d2) <= (x1 + d1).min(x2 + d2)
                && (y1 - d1).max(y2 - d2) <= (y1 + d1).min(y2 + d2));
            let square = (x1 - x2).pow(2) + (y1 - y2).pow(2);
            let (small, large) = (d1.min(d2), d1.max(d2));
            let kind = match square {
                0 if small == large => Coincident,
                n if n < (large - small).pow(2) && d1 > d2 => FirstContainsSecond,
                n if n < (large - small).pow(2) => SecondContainsFirst,
                n if n == (large - small).pow(2) && d1 > d2 => FirstContainsSecondTangent,
                n if n == (large - small).pow(2) => SecondContainsFirstTangent,
                n if n < (large + small).pow(2) => Crossing,
                n if n == (large + small).pow(2) => ExternalTangent,
                _ => continue,
            };
            expected.push(([i as u64, j as u64], kind));
        }
    }
    let result = disk_contacts(&input).unwrap();
    let borrowed = (input.len() * size_of::<Disk>()) as u64;
    drop(input);
    let mut actual: Vec<_> = result.iter().map(|hit| (hit.indices, hit.kind)).collect();
    actual.sort_unstable_by_key(|hit| hit.0);
    assert_eq!(actual, expected);
    assert_eq!(result.cost().closed_box_pairs, boxes);
    assert_eq!(result.cost().borrowed_bytes, borrowed);
    assert!(result.cost().peak_controlled_bytes > result.cost().result_allocation_bytes);
}

use super::{FaceProbeSlot, HitRecord, ProbeReadCapacity, ProbeRecord, RationalRecord};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_numeric::{IntegerSign, QuadraticBranch};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();
const UNIT: RationalRecord = RationalRecord {
    sign: IntegerSign::Positive,
    numerator_words: 1,
    denominator_words: 1,
};

fn record() -> ProbeRecord {
    ProbeRecord { values: [UNIT; 6], hit: None, refinement_bits: 0 }
}

#[test]
fn scan_separates_axis_endpoint_and_hit_widths_across_words() {
    let capacity = ProbeReadCapacity::new(65, true).unwrap();
    let mut record = record();
    record.values[4].numerator_words = 2;
    record.values[5].sign = IntegerSign::Zero;
    record.values[5].numerator_words = 0;
    record.hit = Some(HitRecord {
        arrival_half: 6,
        target_component: 1,
        target_cycle: 2,
        center: UNIT,
        root: Some((
            QuadraticBranch::Positive,
            RationalRecord { denominator_words: 3, ..UNIT },
        )),
    });
    let slot = FaceProbeSlot(Some(record));
    // 每份分子和分母仍间隔三个字。故意保留尾部脏数据。
    let mut row = [1, u32::MAX, u32::MAX, 1, u32::MAX, u32::MAX].repeat(8);
    row[0] = u32::MAX;
    row[4 * 6 + 1] = 1;
    row[7 * 6 + 4] = 0;
    row[7 * 6 + 5] = 1;
    assert_eq!(slot.widths(&row, &capacity, TOKEN).unwrap(), [32, 33, 65]);
    let mut workspace = [u32::MAX; 12];
    let probe = slot.read(&row, &capacity, &mut workspace, TOKEN).unwrap();
    assert_eq!(probe.start[0].numerator().magnitude().bit_len(), 33);
    assert!(probe.start[1].numerator().magnitude().limbs().is_empty());
    let hit = probe.hit.unwrap();
    assert_eq!(hit.x_parts().1.unwrap().1.denominator().bit_len(), 65);
    assert_eq!((hit.arrival_half, hit.target_component, hit.target_cycle), (6, 1, 2));

    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(slot.widths(&row, &capacity, state.token()).unwrap_err().code, ErrorCode::Cancelled);
}

#[test]
fn scan_rejects_malformed_hit_prefixes_and_full_read_still_checks_reduction() {
    let capacity = ProbeReadCapacity::new(33, true).unwrap();
    let row = [1, 2, 1, 0].repeat(8);
    let run = |center: RationalRecord, row: &[u32], code: ErrorCode| {
        let mut record = record();
        record.hit = Some(HitRecord {
            arrival_half: 0, target_component: 0, target_cycle: 0, center, root: None,
        });
        let slot = FaceProbeSlot(Some(record));
        assert_eq!(slot.widths(row, &capacity, TOKEN).unwrap_err().code, code);
        let error = slot.read(row, &capacity, &mut [0; 8], TOKEN).err().unwrap();
        assert_eq!(error.code, code);
    };
    // 长度超槽、位长超过按字取整的许可、非空尾零、零分母和非法零符号。
    let invalid = ErrorCode::InternalInvariantViolation;
    run(RationalRecord { numerator_words: 3, ..UNIT }, &row, invalid);
    run(RationalRecord { numerator_words: 2, ..UNIT }, &row, invalid);
    run(RationalRecord { denominator_words: 2, ..UNIT }, &row, invalid);
    run(RationalRecord { denominator_words: 0, ..UNIT }, &row, ErrorCode::CandidateRejected);
    run(RationalRecord { sign: IntegerSign::Zero, ..UNIT }, &row, invalid);
    run(UNIT, &row[..6 * 4], invalid);

    let mut record = record();
    record.hit = Some(HitRecord {
        arrival_half: 7, target_component: 9, target_cycle: 11, center: UNIT, root: None,
    });
    let slot = FaceProbeSlot(Some(record));
    let mut dirty = row;
    dirty[6 * 4] = 2;
    dirty[6 * 4 + 2] = 2;
    assert_eq!(slot.widths(&dirty, &capacity, TOKEN).unwrap(), [1, 1, 2]);
    let error = slot.read(&dirty, &capacity, &mut [0; 8], TOKEN).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
}

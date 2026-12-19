use super::{entry::{budget, execute}, scalar, super::{AlgebraicDistanceSource::Region, Arena, Scalar, storage}};
use crate::{LineProjectionFrame as Frame, PublishedAlgebraicRegion, publish_round_union,
    region_boolean::WORKING_SET_LIMIT, segment_profile::{ClearanceSupport, RoundSupport}};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::{LedgerState, ResourceLedger};

mod parts;

const NONE: CancellationToken<'static> = CancellationToken::empty();

fn disks() -> PublishedAlgebraicRegion {
    let inputs = [0,12].map(|x| RoundSupport {
        support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(x,0)).unwrap()), diameter_nm: 6,
    });
    publish_round_union(&inputs,NONE,0).unwrap()
}

fn closed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
}

#[test]
fn rejects_bad_piece_order_branch_coverage_and_frozen_binding() {
    let r = disks();
    let source = Region(&r);
    let frame = Frame::from_integers([1,0],[3,4]);
    for fault in 0..9 {
        let ledger = budget(source,frame,NONE,0,WORKING_SET_LIMIT).unwrap();
        let e = execute(source,frame,&ledger,NONE,|order,spans,output| {
            assert_eq!(output.len(),2);
            match fault {
                0 => order[1] = order[0],
                1 => order.swap(0,1),
                2 => spans[order[0]].swap(0,1),
                3 => output[0][1] = output[1][1],
                4 => output[1] = output[0],
                _ => {}
            }
        }, |words| {
            // 两行有九个偏移、两个单点位。检查实际冻结记录，错绑时禁止重放损坏的表达式。
            let data = 12;
            let start = data + words[5] as usize;
            match fault {
                5 => words[10] = 1,
                6 => words[data] = 2,
                7 => words[6] = words[5],
                8 => words[start+1] = u32::MAX,
                _ => {}
            }
        },|| panic!("损坏项 {fault} 不得提交")).err().unwrap();
        assert_eq!(e.code,ErrorCode::CandidateRejected,"损坏项 {fault}");
        closed(&ledger);
    }
}

#[test]
fn a_zero_leaf_cannot_hide_a_corrupted_frozen_denominator() {
    let r = disks();
    let source = Region(&r);
    // 第一段由 [-3,3] 移为 [0,6]。零叶有空分子和唯一的分母字 1。
    let frame = Frame::from_integers([-3,0],[1,0]);
    let ledger = budget(source,frame,NONE,0,WORKING_SET_LIMIT).unwrap();
    let e = execute(source,frame,&ledger,NONE,|_,_,_| {},|words| {
        assert_eq!(words[0],2);
        let first = 12 + words[5] as usize;
        let record = &mut words[first..];
        let root = record[1] as usize;
        assert_eq!(record[3+3*root],0);
        let offset = 3 + 3*record[0] as usize + record[4+3*root] as usize;
        assert_eq!(record[offset..offset+4],[0,0,1,1]);
        record[offset+3] = 0;
    },|| panic!("损坏的零叶不得交付")).err().unwrap();
    assert_eq!(e.code,ErrorCode::CandidateRejected);
    closed(&ledger);
}

#[test]
fn shared_limbs_one_byte_short_and_commit_cancellation() {
    let r = disks();
    let source = Region(&r);
    let one = [1u32];
    let q = RationalInputLimbs { sign: IntegerSign::Positive, numerator: &one, denominator: &one };
    let frame = Frame::from_limbs([q;2],[q;2]);
    let state = CancellationState::new();
    let cancel = state.token();
    let ledger = budget(source,frame,cancel,0,WORKING_SET_LIMIT).unwrap();
    let (_,cost) = execute(source,frame,&ledger,cancel,|_,_,_| {},|_| {},|| {}).unwrap();
    assert_eq!(cost.borrowed_bytes,r.borrowed_bytes().unwrap()+4+cancel.borrowed_state_bytes() as u64);
    assert_eq!(ledger.snapshot().state,LedgerState::ClosedWithResult);
    let peak = cost.peak_controlled_bytes;
    let low = budget(source,frame,cancel,0,peak-1).unwrap();
    let e = execute(source,frame,&low,cancel,|_,_,_| {},|_| {},|| panic!("预算少一字节")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    closed(&low);
    let exact = budget(source,frame,cancel,0,peak).unwrap();
    let e = execute(source,frame,&exact,cancel,|_,_,_| {},|_| {},|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(exact.snapshot().high_water,peak);
    closed(&exact);
    std::println!("共用有理幅值帧的双盘投影受控峰值 {peak} 字节");
}

#[test]
fn dependent_radicals_compare_equal_across_different_local_tables() {
    let r = PublishedAlgebraicRegion::empty();
    let frame = Frame::from_integers([0,0],[1,0]);
    let ledger = budget(Region(&r),frame,NONE,0,WORKING_SET_LIMIT).unwrap();
    {
        let mut w = Arena::new(&ledger,NONE).unwrap();
        let a = Scalar::integer(&mut w,8).unwrap().sqrt(&mut w).unwrap();
        let two = Scalar::integer(&mut w,2).unwrap();
        let b = two.sqrt(&mut w).unwrap().mul(&mut w,two).unwrap();
        let x = storage::prepare(&w,a.0,&ledger,NONE).unwrap();
        let y = storage::prepare(&w,b.0,&ledger,NONE).unwrap();
        assert_ne!(x.as_slice(),y.as_slice());
        let mut query = Arena::new(&ledger,NONE).unwrap();
        assert_eq!(scalar::compare(&mut query,x.as_slice(),y.as_slice()).unwrap(),core::cmp::Ordering::Equal);
    }
    ledger.seal().unwrap();
    closed(&ledger);
}

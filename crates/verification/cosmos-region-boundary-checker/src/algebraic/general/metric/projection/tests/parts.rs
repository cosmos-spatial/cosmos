//! 覆盖与归并本身不能区分错挂源号。两组相切圆盘给出分离的两个已发布点。
use super::*;
use crate::{
    AlgebraicDistanceSource::WireIntersection, PublishedErosion, PublishedRegionRef::Algebraic,
    intersect_published_boundaries,
};

fn tangencies() -> PublishedErosion {
    let below = disks();
    let raised = [0,12].map(|x| RoundSupport {
        support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(x,6)).unwrap()), diameter_nm:6,
    });
    let above = publish_round_union(&raised,NONE,0).unwrap();
    let result = intersect_published_boundaries([Algebraic(&below),Algebraic(&above)],NONE,0).unwrap();
    assert_eq!((result.curves.len(),result.points.len()),(0,2));
    result
}

#[test]
fn misbound_points_fail_even_when_the_complete_parameter_set_is_unchanged() {
    let hit = tangencies();
    let source = WireIntersection(&hit.curves,&hit.points);
    let frame = Frame::from_integers([0,0],[1,0]);
    let ledger = budget(source,frame,NONE,0,WORKING_SET_LIMIT).unwrap();
    let e = execute(source,frame,&ledger,NONE,|order,spans,out| {
        assert_eq!(out.len(),2);
        // 闭区间、顺序、覆盖及冻结字均正确，仅原点对应关系错误。
        spans.swap(0,1);
        order.swap(0,1);
    },|_| {},|| panic!("不得发布错位的点")).err().unwrap();
    assert_eq!(e.code,ErrorCode::CandidateRejected);
    closed(&ledger);
}

#[test]
fn neither_end_of_a_singleton_may_be_replaced_by_another_value() {
    use super::super::verify_edge::verify_point;
    let hit = tangencies();
    let source = WireIntersection(&hit.curves,&hit.points);
    let frame = Frame::from_integers([0,0],[1,0]);
    let ledger = budget(source,frame,NONE,0,WORKING_SET_LIMIT).unwrap();
    let mut digits = [[0;2];4];
    let input = crate::publication::line_projection::frame_inputs(frame,&mut digits);
    {
        let mut w = Arena::new(&ledger,NONE).unwrap();
        let make = |w:&mut Arena<'_,'_>, n| Scalar::integer(w,n).unwrap();
        let point = [make(&mut w,0),make(&mut w,3)];
        let a = storage::prepare(&w,point[0].0,&ledger,NONE).unwrap();
        let b = storage::prepare(&w,point[1].0,&ledger,NONE).unwrap();
        let (x,y) = (a.as_slice(),b.as_slice());
        verify_point(&mut w,input,point,[x,x]).unwrap();
        for row in [[x,y],[y,x]] {
            assert_eq!(verify_point(&mut w,input,point,row).unwrap_err().code,ErrorCode::CandidateRejected);
        }
    }
    ledger.seal().unwrap();
    closed(&ledger);
}

#[test]
fn point_only_report_charges_both_owners_and_releases_failed_work() {
    let hit = tangencies();
    let source = WireIntersection(&hit.curves,&hit.points);
    let frame = Frame::from_integers([3,4],[3,4]);
    let stop = CancellationState::new();
    let token = stop.token();
    let full = budget(source,frame,token,0,WORKING_SET_LIMIT).unwrap();
    let (image,cost) = execute(source,frame,&full,token,|_,_,_| {},|_| {},|| {}).unwrap();
    assert_eq!((image.interval_count(),cost.projected_edge_count),(2,0));
    assert_eq!(cost.borrowed_bytes,hit.curves.borrowed_bytes().unwrap()
        + hit.points.borrowed_bytes().unwrap() + token.borrowed_state_bytes() as u64);
    let peak = cost.peak_controlled_bytes;
    let low = budget(source,frame,token,0,peak-1).unwrap();
    let err = execute(source,frame,&low,token,|_,_,_| {},|_| {},|| panic!("超预算交付")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    closed(&low);
    let exact = budget(source,frame,token,0,peak).unwrap();
    let err = execute(source,frame,&exact,token,|_,_,_| {},|_| {},|| stop.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    closed(&exact);
}

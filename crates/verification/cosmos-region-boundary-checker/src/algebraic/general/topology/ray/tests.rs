use super::*;
use crate::algebraic::general::{WORKING_SET_LIMIT,controls};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;
use cosmos_runtime::ResourceLedger;

fn ledger()->ResourceLedger {
    ResourceLedger::new(0,controls().unwrap(),WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap()
}

#[test]
fn quadrant_arc_keeps_exact_hits_half_open_crossings_and_axis_sign() {
    let ledger=ledger();
    let mut g=Geometry::new(&ledger,CancellationToken::empty()).unwrap();
    let [zero,five,rho]=[0,5,25].map(|n|g.integer(n).unwrap());
    let circle=Carrier::Circle {center:[zero;2],rho,radius:five};
    let ends=[[five,zero],[zero,five]];
    for (point,expected) in [
        ([3,4],(true,0)),
        ([-1,4],(false,1)),
        ([6,4],(false,0)),
        ([-1,5],(false,0)),
        ([0,5],(true,0)),
    ] {
        let p=point.map(|v|g.integer(v).unwrap());
        assert_eq!(edge(&mut g,circle,ends,p).unwrap(),expected);
    }
    let p=[3,-1].map(|v|g.integer(v).unwrap());
    assert_eq!(positive_y(&mut g,circle,ends,p).unwrap(),(false,1));
}

#[test]
fn unavailable_enclosure_still_crosses_exactly() {
    let ledger=ledger();
    let cancel=CancellationToken::empty();
    let mut g=Geometry::new(&ledger,cancel).unwrap();
    let [zero,one]=[0,1].map(|n|g.integer(n).unwrap());
    let line=Carrier::Line([one,zero,one]);
    let ends=[[one,zero],[one,one]];
    let height=g.numbers.append_rational(RationalInputLimbs {
        sign:IntegerSign::Positive,numerator:&[1],denominator:&[0,0,0,0,0,1],
    },cancel).unwrap();
    assert!(height.bounds().is_none());
    assert_eq!(edge(&mut g,line,ends,[zero,height]).unwrap(),(false,1));
}

#[test]
fn cancellation_precedes_proven_ray_miss() {
    let ledger=ledger();
    let cancel=CancellationState::new();
    let mut g=Geometry::new(&ledger,cancel.token()).unwrap();
    let [zero,one,two]=[0,1,2].map(|n|g.integer(n).unwrap());
    let line=Carrier::Line([one,zero,one]);
    let ends=[[one,zero],[one,one]];
    let point=[two,two];
    assert!(misses(ends,point));
    cancel.request_cancel();
    assert_eq!(edge(&mut g,line,ends,point).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(positive_y(&mut g,line,ends,point).unwrap_err().code,ErrorCode::Cancelled);
}

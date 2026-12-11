use super::*;
use crate::algebraic::{AlgebraicBoundaryPiece,AlgebraicCoordinate,DiskOffsetAdmission};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;
use cosmos_pointset_checker::{Point,RawPoint32};
use core::cmp::Ordering;

#[test]
fn diamond_frozen_general_and_compact_are_the_same_eight_directed_pieces() {
    let xy=[[-4,0],[0,-4],[4,0],[0,4]];
    let points=xy.map(|[x,y]|Point::try_from_i32(RawPoint32::new(x,y)).unwrap());
    let lines=core::array::from_fn::<_,4,_>(|i|DirectedFragment::Segment {start:xy[i],end:xy[(i+1)%4]});
    let source=crate::publish_integer_contours(&[&lines],None,CANCEL,0).unwrap();
    let result=offset_published_region(&source,1,CANCEL).unwrap();
    let admission=DiskOffsetAdmission::new(&points,1,CANCEL,0).unwrap();
    let mut candidate=admission.candidate(4).unwrap();
    for p in points {candidate.append(p).unwrap();}
    let compact=candidate.verify_and_publish().unwrap();
    assert_eq!(compact.piece_count(),8);
    let general=result.general().unwrap().unwrap();
    assert_eq!(general.len(),8);
    let ledger=ledger(&source,WORKING_SET_LIMIT);
    let mut values=numbers::Numbers::new(&ledger).unwrap();
    let mut eval=evaluate::Evaluator::new(&ledger,CANCEL);
    let mut matched=[false;8];
    for i in 0..8 {
        let (ends,arc)=match compact.piece(i).unwrap() {
            AlgebraicBoundaryPiece::Segment(s)=>(s.endpoints(),None),
            AlgebraicBoundaryPiece::Arc(a)=>(a.endpoints(),Some(a)),
            _=>panic!("凸路径应直接给出紧凑曲段"),
        };
        let ends=ends.map(|p|p.coordinates().map(|x|scalar(x,&mut values)));
        let (at,observed)=(0..8).find_map(|index| {
            if matched[index] {return None;}
            let g=general.edge(index).unwrap();
            if g.arc.is_some()!=arc.is_some() {return None;}
            ends.into_iter().flatten().zip(g.ends.into_iter().flatten()).all(|(x,y)| {
                eval.compare_views(values.get(x).unwrap(),y).unwrap()==Ordering::Equal
            }).then_some((index,g))
        }).expect("一般路径应返回同一对有向端点");
        matched[at]=true;
        if let Some(arc)=arc {
            assert_eq!(core::mem::discriminant(&arc.direction()),core::mem::discriminant(&observed.arc.unwrap()));
            let [h,k]=arc.center().coordinates();
            for (compact,general) in [h,k,arc.radius()].into_iter().zip([observed.carry[0],observed.carry[1],observed.carry[3]]) {
                let coordinate=scalar(compact,&mut values);
                assert_eq!(eval.compare_views(values.get(coordinate).unwrap(),general).unwrap(),Ordering::Equal);
            }
        }
    }
    assert!(matched.into_iter().all(|found|found));
}

fn scalar(value:AlgebraicCoordinate,store:&mut numbers::Numbers<'_>)->numbers::Value {
    let (base,weight,root)=value.radical_quotient().unwrap();
    if weight==0 {return store.integer(base,CANCEL).unwrap();}
    let weight=i32::try_from(weight).unwrap();
    let root=u32::try_from(root).unwrap();
    let base_sign=if base<0 {IntegerSign::Negative} else if base>0 {IntegerSign::Positive} else {IntegerSign::Zero};
    let weight_sign=if weight<0 {IntegerSign::Negative} else {IntegerSign::Positive};
    let base_words=[u32::try_from(base.unsigned_abs()).unwrap()];
    let mut common=weight.unsigned_abs();
    let mut rest=root;
    while rest!=0 { (common,rest)=(rest,common%rest); }
    store.append_quadratic(
        RationalInputLimbs {sign:IntegerSign::Positive,numerator:&[root],denominator:&[1]},
        [
            RationalInputLimbs {sign:base_sign,numerator:&base_words[..usize::from(base!=0)],denominator:&[1]},
            RationalInputLimbs {sign:weight_sign,numerator:&[weight.unsigned_abs()/common],denominator:&[root/common]},
        ],
        CANCEL,
    ).unwrap()
}

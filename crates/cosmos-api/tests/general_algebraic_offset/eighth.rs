use cosmos_api::{
    AlgebraicBoundaryPieceView::Arc, AlgebraicRationalView, AlgebraicRegion,
    AlgebraicScalarPart::{Constant,Denominator,Radicand,Weight}, AlgebraicScalarView,
    CancellationToken, IntegerSign,
};
use cosmos_intersection::{
    RationalInputLimbs,check_rational_input,
    algebraic_pair::{AlgebraicCoordinateFormula,AlgebraicPointFormula,algebraic_point_cmp},
};
use cosmos_numeric::{NaturalCapacity,RadicalExpression,RadicalWorkspace,RationalRef,field_integer};
use core::cmp::Ordering::Equal;

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

pub(super) fn assert_frozen_point(offset:&AlgebraicRegion,k:i32) {
    let mut matched=0;
    for i in 0..offset.boundary_piece_count() {
        let Some(Arc(edge))=offset.boundary_piece_view(i) else {continue;};
        for [x,y] in edge.endpoints {
            if y.source_root_count()!=2 || y.coefficient(Weight,0).unwrap().sign()>=0 {continue;}
            let k=i64::from(k);
            let d2=2*k*k;
            let d5=5*k*k;
            let roots=[y.source_radicand(0).unwrap(),y.source_radicand(1).unwrap()];
            let ids=roots.map(|root| read_small_positive(root));
            if ids != [d2,d5] && ids != [d5,d2] {continue;}
            let [d,e]=roots.map(rational);
            let roots=[&d,&e];
            let rows=110;
            let width=48;
            let mut buffer=vec![0;RadicalWorkspace::words(rows,2,width).unwrap()];
            let mut w=RadicalWorkspace::new(&mut buffer,rows,&roots,width,CANCEL).unwrap();
            let actual=AlgebraicPointFormula([import(&mut w,x,ids),import(&mut w,y,ids)]);
            let [m2,m5]=if ids[0]==d2 {[1,2]} else {[2,1]};
            let xx=terms(&mut w,&[(0,13*k),(m2,2),(m5,-2)]);
            let yy=terms(&mut w,&[(0,-5*k*k),(m2,76*k),(m5,52*k),(3,8)]);
            let zero=w.integer(0).unwrap();
            let minus=w.integer(-1).unwrap();
            let denominator=w.integer(8).unwrap();
            let expected=AlgebraicPointFormula([
                formula(xx,zero,zero,denominator),formula(zero,minus,yy,denominator),
            ]);
            if algebraic_point_cmp(&mut w,actual,expected).unwrap()==Equal {matched+=1;}
        }
    }
    assert_eq!(matched,2,"真八次顶点须在两个实际有向片段中按完整精确值回读");
}

fn formula(constant:usize,weight:usize,radicand:usize,denominator:usize)->AlgebraicCoordinateFormula {
    AlgebraicCoordinateFormula {numerator:RadicalExpression {constant,weight,radicand},denominator}
}

fn import(w:&mut RadicalWorkspace<'_, '_,'_>,x:AlgebraicScalarView<'_>,roots:[i64;2])->AlgebraicCoordinateFormula {
    let mut remap=vec![];
    for axis in 0..x.source_root_count() {
        let root=read_small_positive(x.source_radicand(axis).unwrap());
        remap.push(1<<roots.iter().position(|&r|r==root).unwrap());
    }
    let [c,b,d,q]=[Constant,Weight,Radicand,Denominator].map(|part| {
        let values:Vec<_>=(0usize..1<<x.source_root_count()).map(|mask| {
            let target=remap.iter().enumerate().filter(|(axis,_)|mask&(1<<axis)!=0).map(|(_,m)|m).sum();
            (target,rational(x.coefficient(part,mask).unwrap()))
        }).collect();
        let refs:Vec<_>=values.iter().map(|(m,v)|(*m,v)).collect();
        w.row(&refs).unwrap()
    });
    formula(c,b,d,q)
}

fn rational(view:AlgebraicRationalView<'_>)->RationalRef<'_,'_> {
    let sign= match view.sign() {-1=>IntegerSign::Negative,0=>IntegerSign::Zero,1=>IntegerSign::Positive,_=>unreachable!()};
    let words=view.numerator_limbs().len().max(view.denominator_limbs().len())+1;
    let mut workspace=vec![0;words*4];
    let cap=NaturalCapacity::for_max_bits((words*32) as u64).unwrap();
    check_rational_input(RationalInputLimbs {
        sign,numerator:view.numerator_limbs(),denominator:view.denominator_limbs(),
    },&mut workspace,&cap,&cap,CANCEL).unwrap()
}

fn read_small_positive(view:AlgebraicRationalView<'_>)->i64 {
    assert_eq!(view.sign(),1);
    assert_eq!(view.denominator_limbs(),[1]);
    view.numerator_limbs().iter().rev().fold(0i64,|first,&limb| (first<<32)+i64::from(limb))
}

fn terms(w:&mut RadicalWorkspace<'_, '_,'_>,input:&[(usize,i64)])->usize {
    let words:Vec<_>=input.iter().map(|(_,n)|[n.unsigned_abs() as u32,(n.unsigned_abs()>>32) as u32]).collect();
    let vals:Vec<_>=input.iter().zip(&words).map(|(&(mask,n),words)| {
        let sign=if n<0 {IntegerSign::Negative} else {IntegerSign::Positive};
        (mask,field_integer(sign,&words[..if words[1]==0 {1}else{2}],CANCEL).unwrap())
    }).collect();
    let refs:Vec<_>=vals.iter().map(|(m,v)|(*m,v)).collect();
    w.row(&refs).unwrap()
}

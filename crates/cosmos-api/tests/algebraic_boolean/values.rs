use cosmos_api::{AlgebraicBoundaryPieceView,AlgebraicRegion,AlgebraicRationalView,AlgebraicScalarPart::*,AlgebraicScalarView,
    CancellationToken,IntegerSign};
use cosmos_intersection::{RationalInputLimbs,algebraic_pair::{
    AlgebraicCoordinateFormula,AlgebraicPointFormula,algebraic_point_cmp,
},check_rational_input};
use cosmos_numeric::{NaturalCapacity,RadicalExpression,RadicalWorkspace,RationalRef,field_integer};
use core::cmp::Ordering::Equal;

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

/// 精确检查常数、√2、√5 的具名线性点，两端必须在冻结读取路径实际出现。
pub(super) fn count(region:&AlgebraicRegion,expected:[[i64;3];2])->usize {
    let mut count=0;
    for i in 0..region.boundary_piece_count() {
        let ends=match region.boundary_piece_view(i).unwrap() {
            AlgebraicBoundaryPieceView::Segment(s)=>s.endpoints,
            AlgebraicBoundaryPieceView::Arc(a)=>a.endpoints,
            _=>panic!("需要实际宽结果"),
        };
        for [x,y] in ends {
            let values=[x,y];
            let mut ids=Vec::new();
            for value in values {
                for i in 0..value.source_root_count() {
                    let id=positive_integer(value.source_radicand(i).unwrap());
                    if !ids.contains(&id) {ids.push(id);}
                }
            }
            if ids.len()!=2 {continue;}
            let mut rebase=[None;2];
            for (i,root) in ids.iter().copied().enumerate() {
                for (slot,d) in [2,5].into_iter().enumerate() {
                    let q=root/d;
                    let factor=q.isqrt();
                    if root%d==0 && factor*factor==q {rebase[slot]=Some((i,factor));}
                }
            }
            let [Some(d),Some(e)]=rebase else {continue;};
            let roots=[ids[0] as u32,ids[1] as u32];
            let [a,b]=roots.each_ref().map(|r|field_integer(IntegerSign::Positive,core::slice::from_ref(r),CANCEL).unwrap());
            let roots=[&a,&b];
            let mut buffer=vec![0;RadicalWorkspace::words(110,2,64).unwrap()];
            let mut w=RadicalWorkspace::new(&mut buffer,110,&roots,64,CANCEL).unwrap();
            let p=AlgebraicPointFormula(values.map(|value|import(&mut w,value,&ids)));
            let scale=d.1*e.1;
            let q=AlgebraicPointFormula(expected.map(|[a,b,c]|{
                let constant=row(&mut w,&[(0,a*scale),(1<<d.0,b*e.1),(1<<e.0,c*d.1)]);
                let zero=w.integer(0).unwrap();
                let denominator=w.integer(scale as i32).unwrap();
                AlgebraicCoordinateFormula {numerator:RadicalExpression {constant,weight:zero,radicand:zero},denominator}
            }));
            if algebraic_point_cmp(&mut w,p,q).unwrap()==Equal {count+=1;}
        }
    }
    count
}

fn import(w:&mut RadicalWorkspace<'_, '_,'_>,v:AlgebraicScalarView<'_>,roots:&[i64])->AlgebraicCoordinateFormula {
    let axes:Vec<_>=(0..v.source_root_count()).map(|i|{
        let root=positive_integer(v.source_radicand(i).unwrap());
        1<<roots.iter().position(|&d|d==root).unwrap()
    }).collect();
    let [constant,weight,radicand,denominator]=[Constant,Weight,Radicand,Denominator].map(|p|{
        let entries:Vec<_>=(0..1<<axes.len()).map(|mask|{
            let out=axes.iter().enumerate().filter(|(i,_)|mask&(1<<i)!=0).map(|(_,slot)|slot).sum();
            (out,borrow(v.coefficient(p,mask).unwrap()))
        }).collect();
        let refs:Vec<_>=entries.iter().map(|(mask,value)|(*mask,value)).collect();
        w.row(&refs).unwrap()
    });
    AlgebraicCoordinateFormula {numerator:RadicalExpression {constant,weight,radicand},denominator}
}

fn borrow(v:AlgebraicRationalView<'_>)->RationalRef<'_,'_> {
    let w=v.numerator_limbs().len().max(v.denominator_limbs().len())+1;
    let mut buf=vec![0;4*w];
    let cap=NaturalCapacity::for_max_bits(32*w as u64).unwrap();
    check_rational_input(RationalInputLimbs {
        numerator:v.numerator_limbs(),denominator:v.denominator_limbs(),
        sign:match v.sign() {-1=>IntegerSign::Negative,0=>IntegerSign::Zero,1=>IntegerSign::Positive,_=>unreachable!()},
    },&mut buf,&cap,&cap,CANCEL).unwrap()
}

fn positive_integer(v:AlgebraicRationalView<'_>)->i64 {
    assert_eq!(v.sign(),1);
    assert_eq!(v.denominator_limbs(),[1]);
    v.numerator_limbs().iter().rev().fold(0i64,|n,&d|(n<<32)+i64::from(d))
}

fn row(w:&mut RadicalWorkspace<'_, '_,'_>,pairs:&[(usize,i64)])->usize {
    let words:Vec<_>=pairs.iter().map(|(_,n)|u32::try_from(n.unsigned_abs()).unwrap()).collect();
    let vals:Vec<_>=pairs.iter().zip(&words).map(|(&(mask,n),word)|{
        let sign=if n<0 {IntegerSign::Negative} else if n>0 {IntegerSign::Positive} else {IntegerSign::Zero};
        let magnitude=if n==0 {&[]}else{core::slice::from_ref(word)};
        (mask,field_integer(sign,magnitude,CANCEL).unwrap())
    }).collect();
    let refs:Vec<_>=vals.iter().map(|(m,v)|(*m,v)).collect();
    w.row(&refs).unwrap()
}

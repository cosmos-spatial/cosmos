use crate::algebraic::{AlgebraicBoundaryPiece,AlgebraicCoordinate,AlgebraicPoint};
use crate::algebraic::general::{geometry::{Carrier,Geometry,Point,SourceEdge},numbers::Value};
use crate::error::{capacity_error,rejected,require};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;

pub(super) fn read(g:&mut Geometry<'_, '_>,piece:AlgebraicBoundaryPiece)->Result<SourceEdge> {
    let (carrier,ends,arc)=match piece {
        AlgebraicBoundaryPiece::Segment(piece)=>{
            let [a,b]=piece.normal();
            let abc=[scalar(g,a)?,scalar(g,b)?,scalar(g,piece.offset())?];
            (Carrier::Line(abc),piece.endpoints(),None)
        }
        AlgebraicBoundaryPiece::Arc(piece)=>{
            let center=point(g,piece.center())?;
            let radius=scalar(g,piece.radius())?;
            let [rho]=g.eval.construct_base(&mut g.numbers,[radius],10,|w,[r]|Ok([w.mul(r,r)?]))?;
            (Carrier::Circle {center,radius,rho},piece.endpoints(),Some(piece.direction()))
        }
        AlgebraicBoundaryPiece::Expanded=>return Err(rejected()),
    };
    let [a,b]=ends;
    Ok(SourceEdge {carrier,endpoints:[point(g,a)?,point(g,b)?],arc})
}

pub(in crate::algebraic::general) fn point(g:&mut Geometry<'_, '_>,p:AlgebraicPoint)->Result<Point> {
    let [x,y]=p.coordinates();
    // Cramer 的两轴使用相同正分母和同序活动支。在导入时把这份分母精确移到
    // 各有理系数内，得到共同分母一及共同零判别式。省略零系数不改变共同底域。
    if let (Some((_,_,dx,qx)),Some((_,_,dy,qy)))=(x.radical_sum(),y.radical_sum()) {
        require(dx==dy && qx==qy)?;
    }
    Ok([scalar(g,x)?,scalar(g,y)?])
}

pub(in crate::algebraic::general) fn scalar(g:&mut Geometry<'_, '_>,v:AlgebraicCoordinate)->Result<Value> {
    let cancel=g.eval.cancel;
    if let Some((c,n,d))=v.radical_quotient() {
        require(d>0)?;
        let root=d.isqrt();
        if root*root==d {
            let num=i128::from(c).checked_mul(i128::from(root)).and_then(|v|v.checked_add(n)).ok_or_else(capacity_error)?;
            return g.numbers.append_rational(Ratio::new(num,root)?.view(),cancel);
        }
        if n==0 {return g.integer(c);}
        return g.numbers.append_quadratic(Ratio::new(i128::from(d),1)?.view(),
            [Ratio::new(i128::from(c),1)?.view(),Ratio::new(n,d)?.view()],cancel);
    }
    let (mut c,ws,rs,den)=v.radical_sum().ok_or_else(rejected)?;
    require(den>0)?;
    let mut roots=[0;2];
    let mut weights=[0i128;2];
    let mut count=0;
    for (w,r) in ws.into_iter().zip(rs) {
        if w==0 {continue;}
        require(r>0)?;
        let square=r.isqrt();
        if square*square==r {
            c=c.checked_add(i128::from(w)*i128::from(square)).ok_or_else(capacity_error)?;
        } else if let Some(prior)=roots[..count].iter().position(|&seen|seen==r) {
            weights[prior]+=i128::from(w);
        } else {
            roots[count]=r;
            weights[count]=i128::from(w);
            count+=1;
        }
    }
    let constant=Ratio::new(c,den)?;
    match count {
        0=>g.numbers.append_rational(constant.view(),cancel),
        1=>g.numbers.append_quadratic(Ratio::new(i128::from(roots[0]),1)?.view(),
            [constant.view(),Ratio::new(weights[0],den)?.view()],cancel),
        2=>{
            let roots=[Ratio::new(i128::from(roots[0]),1)?,Ratio::new(i128::from(roots[1]),1)?];
            let [first,last]=[Ratio::new(weights[0],den)?,Ratio::new(weights[1],den)?];
            g.numbers.append_two_roots(roots.each_ref().map(Ratio::view),
                [constant.view(),first.view(),last.view()],cancel)
        }
        _=>Err(rejected()),
    }
}

struct Ratio {
    sign:IntegerSign,
    numerator:[u32;4],
    denominator:[u32;2],
}

impl Ratio {
    fn new(n:i128,d:u64)->Result<Self> {
        require(d!=0)?;
        let mut a=n.unsigned_abs();
        let mut b=u128::from(d);
        while b!=0 {(a,b)=(b,a%b);}
        let magnitude=n.unsigned_abs()/a;
        let d=(u128::from(d)/a) as u64;
        let sign=if n<0 {IntegerSign::Negative} else if n>0 {IntegerSign::Positive} else {IntegerSign::Zero};
        Ok(Self {sign,numerator:core::array::from_fn(|i|(magnitude>>(i*32)) as u32),
            denominator:[d as u32,(d>>32) as u32]})
    }

    fn view(&self)->RationalInputLimbs<'_> {
        RationalInputLimbs {sign:self.sign,numerator:prefix(&self.numerator),denominator:prefix(&self.denominator)}
    }
}

fn prefix(words:&[u32])->&[u32] {
    let count=words.iter().rposition(|&word|word!=0).map_or(0,|i|i+1);
    &words[..count]
}

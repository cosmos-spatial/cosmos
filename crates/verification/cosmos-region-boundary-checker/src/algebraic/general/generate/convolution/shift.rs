use super::{Carrier,Geometry,Point};
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;

/// @brief 以右法向 (dy,−dx) 构造外偏直线及两个同偏移端点。
/// @pre P0 各轴绝对值至多 10^9，radius 为正 u32。
/// @post 法向平方长度至多 8×10^18，单个系数 r·n_i 绝对值小于 i64::MAX。
pub(super) fn parallel(
    g:&mut Geometry<'_, '_>,[[x,y],[u,v]]:[[i64;2];2],radius:u32,
) -> Result<(Carrier,[Point;2])> {
    let [a,b]=[v-y,x-u];
    let norm=a*a+b*b;
    if norm<=0 {return Err(rejected());}
    let radius=i64::from(radius);
    let root=Ratio::new(norm,1);
    let root=root.view();
    let c=Ratio::new(a*x+b*y,1);
    let r=Ratio::new(radius,1);
    let cancel=g.eval.cancel;
    let offset=g.numbers.append_quadratic(root,[c.view(),r.view()],cancel)?;
    let normals=[Ratio::new(a*radius,norm as u64),Ratio::new(b*radius,norm as u64)];
    let mut ends=[[crate::algebraic::general::numbers::Value::UNSET;2];2];
    for (target,source) in ends.iter_mut().zip([[x,y],[u,v]]) {
        for (i,out) in target.iter_mut().enumerate() {
            let term=Ratio::new(source[i],1);
            *out=g.numbers.append_quadratic(root,[term.view(),normals[i].view()],cancel)?;
        }
    }
    Ok((Carrier::Line([g.integer(a)?,g.integer(b)?,offset]),ends))
}

struct Ratio {
    sign:IntegerSign,
    numerator:[u32;2],
    denominator:[u32;2],
}

impl Ratio {
    fn new(x:i64,d:u64)->Self {
        let n=x.unsigned_abs();
        let g=gcd(n,d);
        let [n,d]=[n/g,d/g];
        let sign=if x<0 {IntegerSign::Negative} else if x>0 {IntegerSign::Positive} else {IntegerSign::Zero};
        Self {sign,numerator:[n as u32,(n>>32) as u32],denominator:[d as u32,(d>>32) as u32]}
    }

    fn view(&self)->RationalInputLimbs<'_> {
        RationalInputLimbs {sign:self.sign,numerator:prefix(&self.numerator),denominator:prefix(&self.denominator)}
    }
}

fn prefix(words:&[u32;2])->&[u32] {
    &words[..if words[1]!=0 {2}else{usize::from(words[0]!=0)}]
}

fn gcd(mut a:u64,mut b:u64)->u64 {
    while b!=0 { (a,b)=(b,a%b); }
    a
}

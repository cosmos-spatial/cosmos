use crate::error::{capacity_error,require};
use cosmos_foundation::Result;
use cosmos_intersection::{QuadraticInputLimbs,RationalInputLimbs};
use cosmos_numeric::{IntegerSign,QuadraticBranch};

/// P0 和 u32 半径的直接几何产生至多 128 位的原有理幅值。
#[derive(Clone,Copy,Eq,PartialEq)]
pub(super) struct Ratio {
    negative:bool,
    numerator:[u32;4],
    denominator:[u32;4],
}

impl Ratio {
    pub(super) fn signed(n:i128,d:u128)->Result<Self> {Self::new(n.is_negative(),n.unsigned_abs(),d)}

    pub(super) fn positive(n:u128,d:u128)->Result<Self> {Self::new(false,n,d)}

    pub(super) fn parts(self)->(bool,u128,u128) {
        (self.negative,magnitude(self.numerator),magnitude(self.denominator))
    }

    /// 约分后的非负分数仅在分子与分母都是完全平方数时有有理平方根。
    pub(super) fn exact_root(self)->Option<[u128;2]> {
        let (negative,n,d)=self.parts();
        let [a,b]=[n.isqrt(),d.isqrt()];
        (!negative && b!=0 && a*a==n && b*b==d).then_some([a,b])
    }

    fn new(negative:bool,n:u128,d:u128)->Result<Self> {
        require(d>0)?;
        let mut a=n;
        let mut b=d;
        while b!=0 {(a,b)=(b,a%b);}
        Ok(Self {negative:negative&&n!=0,numerator:words(n/a),denominator:words(d/a)})
    }

    pub(super) fn view(&self)->RationalInputLimbs<'_> {
        let numerator=prefix(&self.numerator);
        let sign=if numerator.is_empty() {IntegerSign::Zero}
            else if self.negative {IntegerSign::Negative} else {IntegerSign::Positive};
        RationalInputLimbs {sign,numerator,denominator:prefix(&self.denominator)}
    }

    pub(super) fn matches(&self,negative:bool,n:u128,d:u128)->Result<bool> {
        require(d>0)?;
        // 用连分数的商余比较实际值，避免乘回两个 128 位数。
        let n0=magnitude(self.numerator);
        if self.negative!=(negative&&n!=0) {return Ok(false);}
        let (mut a,mut b,mut c,mut d)=(n0,magnitude(self.denominator),n,d);
        require(b>0)?;
        loop {
            if a/b!=c/d {return Ok(false);}
            let (r,s)=(a%b,c%d);
            if r==0 || s==0 {return Ok(r==s);}
            (a,b,c,d)=(b,r,d,s);
        }
    }
}

#[derive(Clone,Copy)]
pub(super) struct Axis {
    pub(super) center:Ratio,
    pub(super) root:Option<(bool,Ratio)>,
}
pub(super) type ExactPoint=[Axis;2];
pub(super) type Center=[i64;2];

impl Axis {
    pub(super) fn rational(n:i128,d:u128)->Result<Self> {
        Ok(Self {center:Ratio::signed(n,d)?,root:None})
    }
    pub(super) fn view(&self)->QuadraticInputLimbs<'_> {
        QuadraticInputLimbs {center:self.center.view(),radical:self.root.as_ref().map(|(negative,root)|
            (if *negative {QuadraticBranch::Negative}else{QuadraticBranch::Positive},root.view()))}
    }

    /// @brief 从坐标中点的两倍与平方偏移量生成对应下、上两根。
    /// @post 完全平方分数直接并入有理坐标，保留真无理分支的符号。
    pub(super) fn cut_pair(mid:i64,upper_negative:bool,root:Ratio)->Result<[Self;2]> {
        if let Some([n,d])=root.exact_root() {
            // u128 的整数平方根至多 64 位。与 P0 中点两倍的积在 i128 内。
            let center=i128::from(mid)*(d as i128);
            let offset=2*(n as i128);
            let offset=if upper_negative {-offset}else{offset};
            return Ok([Self::rational(center-offset,2*d)?,Self::rational(center+offset,2*d)?]);
        }
        let mut lower=Self::rational(i128::from(mid),2)?;
        let mut upper=lower;
        lower.root=Some((!upper_negative,root));
        upper.root=Some((upper_negative,root));
        Ok([lower,upper])
    }
}

pub(super) fn square(x:i64)->u128 {u128::from(x.unsigned_abs()).pow(2)}

pub(super) fn radius_square(diameter:u64)->u128 {u128::from(diameter).pow(2)}

pub(super) fn projection([x,y]:Center,[u,v]:Center)->(Center,u128) {
    let [dx,dy]=[u-x,v-y];
    ([-dy,dx],square(dx)+square(dy))
}

pub(super) fn radical_square(weight:i64,room:u128)->Result<u128> {
    // |weight| ≤ 2·10⁹，room < 2⁶⁶，乘积小于 2¹²⁸。受检乘法守住编码边界。
    square(weight).checked_mul(room).ok_or_else(capacity_error)
}

fn words(x:u128)->[u32;4] {core::array::from_fn(|i|(x>>(i*32)) as u32)}
fn magnitude(x:[u32;4])->u128 {
    x.into_iter().enumerate().fold(0,|n,(i,w)|n|(u128::from(w)<<(i*32)))
}
fn prefix(words:&[u32])->&[u32] {
    &words[..words.iter().rposition(|&w|w!=0).map_or(0,|i|i+1)]
}

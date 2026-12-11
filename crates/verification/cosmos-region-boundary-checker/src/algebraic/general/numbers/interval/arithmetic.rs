use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;

const UNIT:i128=1<<24;

/// 两个有序、含端点的有理界，分母为 UNIT。中间界增宽时完全退出过滤。
#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) struct Interval(pub(super) i128,pub(super) i128);

impl Interval {
    pub(super) const ZERO:Self=Self(0,0);
    pub(super) const ONE:Self=Self(UNIT,UNIT);

    pub(super) fn rational(value:RationalInputLimbs<'_>)->Option<Self> {
        let numerator=magnitude(value.numerator)?;
        let numerator=if matches!(value.sign,IntegerSign::Negative) {numerator.checked_neg()?} else {numerator};
        let denominator=magnitude(value.denominator)?;
        if denominator<=0 {return None;}
        let scaled=numerator.checked_mul(UNIT)?;
        Some(Self(scaled.div_euclid(denominator),ceil_div(scaled,denominator)?))
    }

    pub(super) fn add(self,other:Self)->Option<Self> {
        Some(Self(self.0.checked_add(other.0)?,self.1.checked_add(other.1)?))
    }

    pub(super) fn mul(self,other:Self)->Option<Self> {
        let [a,b,c,d]=[
            self.0.checked_mul(other.0)?,self.0.checked_mul(other.1)?,
            self.1.checked_mul(other.0)?,self.1.checked_mul(other.1)?,
        ];
        let low=a.min(b).min(c).min(d);
        let high=a.max(b).max(c).max(d);
        Some(Self(low.div_euclid(UNIT),ceil_div(high,UNIT)?))
    }

    pub(super) fn div(self,other:Self)->Option<Self> {
        if other.0<=0 {return None;}
        let low=self.0.checked_mul(UNIT)?;
        let high=self.1.checked_mul(UNIT)?;
        Some(Self(
            low.div_euclid(other.0).min(low.div_euclid(other.1)),
            ceil_div(high,other.0)?.max(ceil_div(high,other.1)?),
        ))
    }

    /// @pre 调用者已限定实际被开方的实值非负。只裁去外包内无效的负区间。
    pub(super) fn sqrt(self)->Option<Self> {
        let low=u128::try_from(self.0.max(0).checked_mul(UNIT)?).ok()?;
        let high=u128::try_from(self.1.checked_mul(UNIT)?).ok()?;
        let low=low.isqrt();
        let floor=high.isqrt();
        let high=floor+u128::from(floor*floor!=high);
        Some(Self(i128::try_from(low).ok()?,i128::try_from(high).ok()?))
    }
}

fn magnitude(limbs:&[u32])->Option<i128> {
    if limbs.len()>4 {return None;}
    let bits=limbs.iter().rev().fold(0u128,|value,&limb| (value<<32)|u128::from(limb));
    i128::try_from(bits).ok()
}

fn ceil_div(num:i128,den:i128)->Option<i128> {
    num.div_euclid(den).checked_add(i128::from(num.rem_euclid(den)!=0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outward_rounding_covers_negative_ratio_square_root_and_overflow() {
        let floor=(UNIT*2)/3;
        let ratio=RationalInputLimbs {sign:IntegerSign::Negative,numerator:&[2],denominator:&[3]};
        assert!(Interval::rational(ratio)==Some(Interval(-floor-1,-floor)));
        let d=Interval(2*UNIT,2*UNIT);
        let Interval(lo,hi)=d.sqrt().unwrap();
        assert!(lo*lo<2*UNIT*UNIT && hi*hi>2*UNIT*UNIT && hi-lo==1);
        assert!(Interval(i128::MAX,i128::MAX).mul(Interval::ONE).is_none());
        assert!(Interval::ONE.div(Interval(-1,1)).is_none());
    }
}

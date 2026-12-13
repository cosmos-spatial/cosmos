use cosmos_api::{
    AlgebraicRationalView,AlgebraicScalarPart::{Constant,Denominator,Radicand,Weight},AlgebraicScalarView,
};
use core::cmp::Ordering;

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Q(i128,i128);

impl Q {
    fn new(n:i128,d:i128)->Self {
        assert!(d>0);
        let (mut a,mut b)=(n.unsigned_abs(),d as u128);
        while b!=0 {(a,b)=(b,a%b);}
        let a=i128::try_from(a).unwrap();
        Self(n/a,d/a)
    }
    fn add(self,other:Self)->Self {Self::new(self.0*other.1+other.0*self.1,self.1*other.1)}
    fn mul(self,other:Self)->Self {Self::new(self.0*other.0,self.1*other.1)}
    fn sqrt(self)->Option<Self> {
        if self.0<0 {return None;}
        let (a,b)=(self.0.isqrt(),self.1.isqrt());
        (a*a==self.0 && b*b==self.1).then(||Self(a,b))
    }
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct F(Q,Q);

const ZERO:Q=Q(0,1);
const ONE:Q=Q(1,1);

impl F {
    fn add(self,other:Self)->Self {Self(self.0.add(other.0),self.1.add(other.1))}
    fn mul(self,other:Self)->Self {
        Self(self.0.mul(other.0).add(self.1.mul(other.1).mul(Q(2,1))),
            self.1.mul(other.0).add(self.0.mul(other.1)))
    }
    fn square(self)->Self {self.mul(self)}
    fn sign(self)->Ordering {
        let (a,b)=(self.0.0.cmp(&0),self.1.0.cmp(&0));
        if a==Ordering::Equal {return b;}
        if b==Ordering::Equal || a==b {return a;}
        let q=self.0.mul(self.0).add(self.1.mul(self.1).mul(Q(-2,1))).0.cmp(&0);
        if a==Ordering::Less {q.reverse()}else{q}
    }
}

fn rat(v:AlgebraicRationalView<'_>)->Q {
    let mag=|words:&[u32]| {
        assert!(words.len()<=4);
        let t=words.iter().enumerate().fold(0u128,|a,(i,&w)|a+(u128::from(w)<<(32*i)));
        i128::try_from(t).unwrap()
    };
    Q::new(i128::from(v.sign())*mag(v.numerator_limbs()),mag(v.denominator_limbs()))
}

fn data(v:AlgebraicScalarView<'_>)->[F;4] {
    let n=v.source_root_count();
    let mut roots=[F(ONE,ZERO);2];
    for (i,root) in roots.iter_mut().take(n).enumerate() {
        let q=rat(v.source_radicand(i).unwrap());
        *root=if let Some(x)=q.sqrt() {F(x,ZERO)}
            else {F(ZERO,q.mul(Q(1,2)).sqrt().expect("当前精确样例只需要 √2"))};
    }
    [Constant,Weight,Radicand,Denominator].map(|part| {
        let mut ans=F(ZERO,ZERO);
        for mask in 0..(1<<n) {
            let coeff=rat(v.coefficient(part,mask).unwrap());
            if coeff==ZERO {continue;}
            let mut term=F(coeff,ZERO);
            for (i,&root) in roots.iter().take(n).enumerate() {
                if mask&(1<<i)!=0 {term=term.mul(root);}
            }
            ans=ans.add(term);
        }
        ans
    })
}

pub(super) fn integer(v:AlgebraicScalarView<'_>,want:i32) {
    rational(v,i128::from(want),1)
}

pub(super) fn rational(v:AlgebraicScalarView<'_>,numerator:i128,denominator:i128) {
    let [a,b,r,d]=data(v);
    assert_eq!(d.sign(),Ordering::Greater);
    let difference=a.add(d.mul(F(Q::new(-numerator,denominator),ZERO)));
    assert_ne!(r.sign(),Ordering::Less);
    let other=if r.sign()==Ordering::Equal {Ordering::Equal}else{b.sign()};
    assert_eq!(difference.sign(),other.reverse());
    assert_eq!(difference.square(),b.square().mul(r));
}

pub(super) fn quartic(v:AlgebraicScalarView<'_>,positive:bool) {
    let [a,b,r,d]=data(v);
    assert_eq!(a,F(ZERO,ZERO));
    assert_eq!(b.sign(),if positive {Ordering::Greater}else{Ordering::Less});
    assert_eq!(d.sign(),Ordering::Greater);
    assert_eq!(r.sign(),Ordering::Greater);
    assert_eq!(b.square().mul(r),d.square().mul(F(Q(23,1),Q(16,1))));
}

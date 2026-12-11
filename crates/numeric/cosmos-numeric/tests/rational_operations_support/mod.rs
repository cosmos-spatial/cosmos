//! 直接公共入口的测试存储；只有测试允许使用 Vec。
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::*;

pub struct Input {
    raw_n: std::vec::Vec<u32>,
    raw_d: std::vec::Vec<u32>,
    sign: IntegerSign,
    n: std::vec::Vec<u32>,
    d: std::vec::Vec<u32>,
}

impl Input {
    pub fn new(n: &[u32], sign: IntegerSign, d: &[u32]) -> Self {
        Self { raw_n: n.to_vec(), raw_d: d.to_vec(), sign, n: std::vec![0; n.len().max(1)], d: std::vec![0; d.len().max(1)] }
    }

    pub fn small(n: i32, d: u32) -> Self {
        let sign = if n == 0 { IntegerSign::Zero } else if n < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
        let mag = [n.unsigned_abs()];
        Self::new(if n == 0 { &[] } else { &mag }, sign, &[d])
    }

    pub fn view(&mut self) -> RationalRef<'_, '_> {
        let token = CancellationToken::empty();
        let n = integer_from_parts(self.sign, natural_from_canonical_limbs(&self.raw_n, token).unwrap(), token).unwrap();
        let d = integer_from_parts(IntegerSign::Positive, natural_from_canonical_limbs(&self.raw_d, token).unwrap(), token).unwrap();
        let (nc, dc, gc, sc) = rational_normalization_capacity(&n, &d).unwrap();
        let mut g = std::vec![0; gc.limb_capacity()];
        let mut x = std::vec![0; sc.limb_capacity()];
        let mut y = x.clone();
        let mut z = x.clone();
        normalize_rational(&n, &d, &mut self.n, &mut self.d, &mut g, &mut x, &mut y, &mut z,
            &nc, &dc, &gc, &sc, token).unwrap()
    }
}

pub type Binary = for<'n, 'd> fn(
    &RationalRef<'_, '_>, &RationalRef<'_, '_>, &'n mut [u32], &'d mut [u32],
    RationalWorkspace<'_>, &RationalOperationCapacity, CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>>;

pub struct Storage {
    pub n: std::vec::Vec<u32>,
    pub d: std::vec::Vec<u32>,
    pub work: [std::vec::Vec<u32>; 8],
}

impl Storage {
    pub fn new(capacity: &RationalOperationCapacity) -> Self {
        let n = std::vec![0xa5a5a5a5; capacity.result_capacity().limb_capacity()];
        let d = n.clone();
        let work = core::array::from_fn(|_| std::vec![0xabababab; capacity.workspace_capacity().limb_capacity()]);
        Self { n, d, work }
    }

    pub fn parts(&mut self) -> (&mut [u32], &mut [u32], RationalWorkspace<'_>) {
        let [r0, r1, r2, r3, r4, r5, r6, r7] = &mut self.work;
        (&mut self.n, &mut self.d, RationalWorkspace { r0, r1, r2, r3, r4, r5, r6, r7 })
    }

    pub fn binary(&mut self, operation: Binary, left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
        capacity: &RationalOperationCapacity, token: CancellationToken<'_>) -> Result<RationalRef<'_, '_>> {
        let (n, d, workspace) = self.parts();
        operation(left, right, n, d, workspace, capacity, token)
    }

    pub fn root(&mut self, input: &RationalRef<'_, '_>, capacity: &RationalOperationCapacity,
        token: CancellationToken<'_>) -> Result<Option<RationalRef<'_, '_>>> {
        let (n, d, workspace) = self.parts();
        sqrt_rational(input, n, d, workspace, capacity, token)
    }

    pub fn snapshot(&self) -> (std::vec::Vec<u32>, std::vec::Vec<u32>, [std::vec::Vec<u32>; 8]) {
        (self.n.clone(), self.d.clone(), self.work.clone())
    }
}

pub fn assert_parts(value: &RationalRef<'_, '_>, n: &[u32], sign: IntegerSign, d: &[u32]) {
    assert_eq!(value.numerator().sign() as u8, sign as u8);
    assert_eq!(value.numerator().magnitude().limbs(), n);
    assert_eq!(value.denominator().limbs(), d);
}

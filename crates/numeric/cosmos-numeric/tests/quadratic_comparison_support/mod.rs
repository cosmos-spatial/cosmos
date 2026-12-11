//! 真实入口的借用存储；仅测试允许拥有 Vec。
use cosmos_numeric::*;
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;

pub fn irrational<'a, 'n, 'd>(a: &'a RationalRef<'n, 'd>, b: &'a RationalRef<'n, 'd>, branch: QuadraticBranch)
    -> QuadraticRef<'a, 'n, 'd> {
    let (sc, rc, tc) = rational_square_capacity(b).unwrap();
    let mut s = vec![0; sc.limb_capacity()];
    let mut r = vec![0; rc.limb_capacity()];
    let mut t = vec![0; tc.limb_capacity()];
    // 返回值可在三个临时分类槽释放后继续使用。
    QuadraticRef::irrational(a, branch, b, &mut s, &mut r, &mut t, &sc, &rc, &tc, CancellationToken::empty()).unwrap()
}

pub struct Storage {
    pub comparisons: [[Vec<u32>; 2]; 9],
    pub work: [Vec<u32>; 8],
}

impl Storage {
    pub fn new(capacity: &QuadraticComparisonCapacity) -> Self {
        Self { comparisons: core::array::from_fn(|_| core::array::from_fn(|_| vec![91; capacity.comparison_capacity().limb_capacity()])),
            work: core::array::from_fn(|_| vec![92; capacity.workspace_capacity().limb_capacity()]) }
    }

    pub fn parts(&mut self) -> QuadraticWorkspace<'_> {
        let comparisons = self.comparisons.each_mut().map(|[numerator, denominator]| RationalSlot { numerator, denominator });
        let [r0, r1, r2, r3, r4, r5, r6, r7] = &mut self.work;
        QuadraticWorkspace { comparisons, arithmetic: RationalWorkspace { r0, r1, r2, r3, r4, r5, r6, r7 } }
    }

    pub fn compare(&mut self, left: &QuadraticRef<'_, '_, '_>, right: &QuadraticRef<'_, '_, '_>,
        capacity: &QuadraticComparisonCapacity, token: CancellationToken<'_>) -> Result<Ordering> {
        compare_quadratic(left, right, self.parts(), capacity, token)
    }

    pub fn snapshot(&self) -> ([[Vec<u32>; 2]; 9], [Vec<u32>; 8]) {
        (self.comparisons.clone(), self.work.clone())
    }
}

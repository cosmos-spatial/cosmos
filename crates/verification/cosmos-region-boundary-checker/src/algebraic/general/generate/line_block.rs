use super::{Fragments, Geometry, Ordering, Point};
use crate::algebraic::general::numbers::Value;
use cosmos_foundation::Result;

impl Fragments<'_> {
    pub(in crate::algebraic::general) fn line_block(
        &mut self, g: &mut Geometry<'_, '_>, abc: [Value; 3], endpoints: [Point; 2], r: Value, source: usize,
    ) -> Result<()> {
        let cancel = g.eval.cancel;
        let (carriers, points) = g.strip(abc, endpoints, r)?;
        let [a, b, _] = abc;
        let [[x,y], [u,v]] = endpoints;
        // 若源正向为 (−b,a)，则 [A+n,B+n,B−n,A−n] 为逆时针。
        let expected = g.sign(b)?.reverse();
        let forward = if expected == Ordering::Equal { g.cmp(v,y)? == g.sign(a)? } else { g.cmp(u,x)? == expected };
        for j in 0..4 {
            let i = if forward {j} else {3-j};
            let carrier = self.carriers.push(carriers[i], cancel)?;
            let endpoints = if forward { [points[i], points[(i+1)%4]] } else { [points[(i+1)%4], points[i]] };
            self.segment(carrier, endpoints, source, cancel)?;
        }
        Ok(())
    }
}

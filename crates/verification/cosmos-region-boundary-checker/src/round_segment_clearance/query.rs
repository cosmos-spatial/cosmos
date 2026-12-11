use crate::error::{observe, rejected};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::round_segment_clearance::RoundSegment;

#[derive(Clone, Copy)]
pub(super) struct Query<'a> {
    pub input: [&'a [RoundSegment]; 2],
    pub threshold: u32,
}

impl Query<'_> {
    // 小批的原始跨侧积至多 1,024 对，无需申请树和秩表。
    pub fn direct(self) -> bool {
        self.input[0].len().saturating_mul(self.input[1].len()) <= 1024
    }

    pub fn pair(self, [left, right]: [usize; 2]) -> Result<[RoundSegment; 2]> {
        Ok([
            *self.input[0].get(left).ok_or_else(rejected)?,
            *self.input[1].get(right).ok_or_else(rejected)?,
        ])
    }

    /// 构造侧的小批访问器，按左右原位置的字典序逐对访问。
    /// @pre 两侧长度乘积受直接路径上界限制。
    pub fn visit_direct(self, cancel: CancellationToken<'_>,
        mut visit: impl FnMut([usize; 2], [RoundSegment; 2]) -> Result<()>) -> Result<()> {
        observe(cancel)?;
        let [left, right] = self.input;
        if right.is_empty() { return Ok(()); }
        for (i, &first) in left.iter().enumerate() {
            for (j, &second) in right.iter().enumerate() {
                observe(cancel)?;
                visit([i, j], [first, second])?;
            }
        }
        Ok(())
    }
}

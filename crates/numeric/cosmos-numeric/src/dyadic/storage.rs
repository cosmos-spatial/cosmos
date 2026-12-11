use cosmos_foundation::Result;
use cosmos_runtime::BudgetedScratch;

use super::DyadicContext;

// 常见物理尺寸和二进精度的中间积无需单次堆申请。更宽幅值仍走同一算法。
const INLINE: usize = 12;

pub(super) enum Storage<'l> {
    Inline([u32; INLINE]),
    Wide(BudgetedScratch<'l, u32>),
}

impl<'l> Storage<'l> {
    pub(super) const fn empty() -> Self { Self::Inline([0; INLINE]) }

    pub(super) fn new(words: usize, ctx: &DyadicContext<'l, '_>) -> Result<Self> {
        ctx.observe()?;
        if words <= INLINE { return Ok(Self::empty()); }
        Ok(Self::Wide(BudgetedScratch::try_allocate_filled(ctx.ledger, words, 0, ctx.cancel)?))
    }

    pub(super) fn words(&self) -> &[u32] {
        match self {
            Self::Inline(words) => words,
            Self::Wide(words) => words.as_slice(),
        }
    }

    pub(super) fn words_mut(&mut self) -> &mut [u32] {
        match self {
            Self::Inline(words) => words,
            Self::Wide(words) => words.as_mut_slice(),
        }
    }
}

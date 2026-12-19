//! 在单个工作格上求值一个端点的局部根式。只暂存整数界，逐端点归还整张表。
use super::{AlgebraicProjectedScalar, super::AlgebraicMetricExpression};
use crate::algebraic::general::buffer::Buffer;
use crate::error::{observe,rejected};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken,Result};
use cosmos_numeric::{IntegerSign,dyadic::{DyadicContext,DyadicInterval}};
use cosmos_runtime::{BudgetedScratch,ResourceLedger};

#[derive(Clone,Copy)]
struct Bound {
    sign: IntegerSign,
    start: usize,
    end: usize,
}

impl Bound {
    fn digits(self, words: &[u32]) -> Result<(IntegerSign,&[u32])> {
        Ok((self.sign,words.get(self.start..self.end).ok_or_else(rejected)?))
    }
}

/// 暂存只能包含无析构责任的条目。上下界仅在本次调用内以相同的小数位数解释。
struct Table<'l> {
    offsets: BudgetedScratch<'l,[Bound;2]>,
    words: Buffer<'l,u32>,
}

impl<'l> Table<'l> {
    fn push(&mut self, x: &DyadicInterval<'_>, cancel: CancellationToken<'_>) -> Result<()> {
        let mut save = |(sign,limbs): (IntegerSign,&[u32])| -> Result<Bound> {
            let start = self.words.len();
            self.words.extend(limbs,cancel)?;
            Ok(Bound { sign,start,end:self.words.len() })
        };
        self.offsets.push([save(x.lower())?,save(x.upper())?])
    }

    fn read(&self, ctx: &DyadicContext<'l,'_>, id: u32) -> Result<DyadicInterval<'l>> {
        let [lo,hi] = *self.offsets.as_slice().get(id as usize).ok_or_else(rejected)?;
        let words = self.words.as_slice();
        ctx.from_grid_bounds(lo.digits(words)?,hi.digits(words)?)
    }
}

impl AlgebraicProjectedScalar<'_> {
    pub(crate) fn enclosure_control() -> u64 {
        size_of::<(
            [Table<'_>;3], [BudgetedScratch<'_,u32>;4], [Bound;12], [usize;16],
            [AlgebraicMetricExpression<'_>;4], [DyadicInterval<'_>;16], [CancellationToken<'_>;4],
        )>() as u64
    }

    /// @brief 同格包围此参数的分子和正分母，暂不相除。仅重放已核的可达表达式。
    /// @pre 工作格、账目与取消状态来自本轮唯一度量调用。根式取非负实支。
    /// @post 分母界可以暂时跨零，由度量调用按实际分离情况请求整轮细化。
    /// @complexity M 个可达节点，W 个中间界幅值字。O(M) 次区间运算，O(M+W) 临时空间。
    /// @thread_safety 不缓存已算值，单端点结束或失败时回收全部描述符和幅值。
    pub(crate) fn enclose_terms<'l>(
        self, ctx: &DyadicContext<'l,'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<[DyadicInterval<'l>;2]> {
        use AlgebraicMetricExpression::*;
        observe(cancel)?;
        let count = self.expression_count();
        let mut table = Table {
            offsets: BudgetedScratch::try_allocate(ledger,count as usize)?,
            words: Buffer::new(ledger,16)?,
        };
        for id in 0..count {
            observe(cancel)?;
            let get = |i| table.read(ctx,i);
            let value = match self.expression(id).ok_or_else(rejected)? {
                Rational(q) => ctx.ratio(q.0.sign,q.0.numerator,q.0.denominator)?,
                Add(a,b) => ctx.add(&get(a)?,&get(b)?)?,
                Subtract(a,b) => ctx.sub(&get(a)?,&get(b)?)?,
                Multiply(a,b) => ctx.mul(&get(a)?,&get(b)?)?,
                // 已发布表达式给出被开方数非负的证明，粗格会因相消带入负下界。
                Sqrt(a) => ctx.sqrt(&ctx.intersect_nonnegative(get(a)?,None)?)?,
            };
            table.push(&value,cancel)?;
        }
        let [n,d] = self.expression_roots();
        Ok([table.read(ctx,n)?,table.read(ctx,d)?])
    }
}

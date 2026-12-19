//! 精确投影参数按局部表达式解释，根号仅在自己的端点记录内有效。
use super::super::{AlgebraicMetricExpression, Arena, Scalar, storage::Layout};
use super::{PublishedAlgebraicProjection, entry::{borrowed_results,fixed}};
use crate::error::{observe, observe_at, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::ResourceLedger;

/// 只对已通过拓扑映射和字表核验的局部记录重放。直接使用同一记录的分子和分母。
pub(super) fn import(w: &mut Arena<'_, '_>, data: &[u32]) -> Result<Scalar> {
    let layout = Layout::<2>::read(data)?;
    let value = layout.import(w, *layout.ids)?;
    require(value.0[1] == 1 || Scalar([value.0[1],1]).sign(w)? == Ordering::Greater)?;
    Ok(value)
}

/// 两个值独立重放。运算区仅保留调用前前缀，避免跨次比较积累历史表达式。
pub(super) fn compare(w: &mut Arena<'_, '_>, a: &[u32], b: &[u32]) -> Result<Ordering> {
    observe(w.cancel)?;
    let mark = w.mark();
    let x = import(w,a)?;
    let y = import(w,b)?;
    let result = x.compare(w,y);
    w.trim(mark);
    result
}

/// 有向参数 t 的精确表达式，分子除以严格正的分母。根号均取非负实支。
#[derive(Clone, Copy)]
pub struct AlgebraicProjectedScalar<'a> {
    pub(super) owner: &'a PublishedAlgebraicProjection,
    pub(super) data: &'a [u32],
}

impl<'a> AlgebraicProjectedScalar<'a> {
    /// 仅统计此端点可达的表达式节点，编号从零开始。
    pub fn expression_count(self) -> u32 { self.data[0] }

    /// 分子和分母的局部节点编号，不能用于其他端点。
    pub fn expression_roots(self) -> [u32;2] { [self.data[1],self.data[2]] }

    /// O(1) 借用一个节点，其子节点编号严格在前。越界返回 None。
    pub fn expression(self, id: u32) -> Option<AlgebraicMetricExpression<'a>> {
        Layout::<2>::read(self.data).ok()?.expression(id).ok()
    }

    /// 只比较两个仿射参数的真值。若要判断物理先后，调用者须先保证参数帧相同。
    pub fn compare(self, other: Self) -> Result<Ordering> {
        self.compare_with_cancel(other, CancellationToken::empty())
    }

    pub fn compare_with_cancel(self, other: Self, cancel: CancellationToken<'_>) -> Result<Ordering> {
        compare_parameters(self,other,cancel,0)
    }

    /// 精确比较 t 与有符号整数，整数以参数单位给出。
    pub fn compare_integer(self, value: i64) -> Result<Ordering> {
        self.compare_integer_with_cancel(value,CancellationToken::empty())
    }

    pub fn compare_integer_with_cancel(self, value: i64, cancel: CancellationToken<'_>) -> Result<Ordering> {
        compare_integer(self,value,cancel,0)
    }

    /// @brief 只在本次受控调用中重放一或两个局部表达式。同一投影的所有权费用只计一次。
    /// @post 精确等号不依赖编号、结构或近似相等。取消或容量不足时不返回次序。
    /// @complexity 访问两个端点的局部字表，算术成本按实际有理位长与根式消元计。
    /// @thread_safety 同步只读，不复用其他查询的可写状态。
    fn order(
        self, other: Option<Self>, integer: i64, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<Ordering> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let borrowed = borrowed_results(self.owner,other.map(|b| b.owner),cancel)?;
        let ledger = ResourceLedger::new(borrowed,fixed(outer)?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
        let query = || {
            let mut w = Arena::new(&ledger,cancel)?;
            if let Some(b) = other { return compare(&mut w,self.data,b.data); }
            let x = import(&mut w,self.data)?;
            let y = Scalar::integer(&mut w, i128::from(integer))?;
            x.compare(&mut w,y)
        };
        let result = query();
        ledger.seal()?;
        let answer = result?;
        observe_at(cancel, ErrorStage::Commit)?;
        Ok(answer)
    }
}

/// 按各自帧的参数值比较。外层不含两端点所属投影及本次取消状态。
pub fn compare_parameters(
    a: AlgebraicProjectedScalar<'_>, b: AlgebraicProjectedScalar<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Ordering> {
    a.order(Some(b),0,cancel,outer)
}

/// 同样的外层费用合同，精确比较参数与有符号整数。
pub fn compare_integer(
    a: AlgebraicProjectedScalar<'_>, value: i64, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Ordering> {
    a.order(None,value,cancel,outer)
}

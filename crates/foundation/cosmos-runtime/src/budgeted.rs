use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::{BufferElement, BufferLayout, Building, Frozen, LoanBuffer, OwnedBuffer};
use crate::{LedgerState, LiveCharge, PendingCharge, ResourceLedger};

mod cost;
mod compact;
mod compact_cost;
mod shared;
mod shared_cost;
mod shared_query_planning_cost;
mod scratch;
pub use cost::two_buffer_control_cost;
pub use compact_cost::compact_control_cost;
pub use shared::PreparedResult;
pub use shared_cost::{four_shared_results_control_cost, shared_result_control_cost, three_shared_results_control_cost, two_shared_results_control_cost};
pub use shared_query_planning_cost::shared_result_query_planning_control_cost;
pub use scratch::BudgetedScratch;

/// 未取得真实存储时的撤销责任；只持有一份可消费Pending。
struct PendingGuard<'a> {
    ledger: &'a ResourceLedger,
    pending: Option<PendingCharge<'a>>,
}

impl<'a> PendingGuard<'a> {
    /// owner已成功建立后完成一次结算；无可失败步骤或调用方回调。
    fn complete(mut self) -> ReleaseAfterOwner<'a> {
        ReleaseAfterOwner { ledger: self.ledger, live: self.pending.take().map(PendingCharge::complete) }
    }
}

impl Drop for PendingGuard<'_> {
    fn drop(&mut self) {
        if let Some(pending) = self.pending.take() { pending.cancel(); }
    }
}

/// 只在owner字段完整销毁后消费Live；含零容量也保存实际来源，不能换账目。
struct ReleaseAfterOwner<'a> {
    ledger: &'a ResourceLedger,
    live: Option<LiveCharge<'a>>,
}

impl Drop for ReleaseAfterOwner<'_> {
    fn drop(&mut self) {
        if let Some(live) = self.live.take() { live.release(); }
    }
}

/// 封闭组合唯一owner与同来源账目责任，所有字段私有，无detach/into_raw。
///
/// 字段声明顺序是释放合同：owner先完整归还System，release随后退账；
/// 本类型不定义Drop，freeze按值完整拆装同一组合。移动/交换/截短/冻结
/// 均不减费用。forget整个组合只会同时保留存储与费用，不能扩大可用额度。
/// 原生借用绑定ledger寿命，!Send/!Sync保持；不签发结果发布或结构认证。
pub struct BudgetedBuffer<'a, T: BufferElement, State> {
    owner: OwnedBuffer<T, State>,
    release: ReleaseAfterOwner<'a>,
}

impl<T: BufferElement, State> BudgetedBuffer<'_, T, State> {
    /// 精确可读长度；O(1)，无申请或账目变化。
    pub fn len(&self) -> usize { self.owner.len() }
    /// 完整申请容量；截短不减容量，O(1)。
    pub fn capacity(&self) -> usize { self.owner.capacity() }
    /// 当前前缀是否为空；O(1)。
    pub fn is_empty(&self) -> bool { self.owner.is_empty() }
    /// 持续计费的完整请求字节；O(1)，直到真实释放才退账。
    pub fn allocation_bytes(&self) -> u64 { self.owner.allocation_bytes() }
    /// 读取前缀元素；越界IIV，O(1)，错误上下文为空。
    pub fn read(&self, index: usize) -> Result<T> { self.owner.read(index) }
    /// 借出初始化前缀，寿命绑定当前self；O(1)，不延长owner/ledger寿命。
    pub fn as_slice(&self) -> &[T] { self.owner.as_slice() }
}

impl<'a, T: BufferElement> BudgetedBuffer<'a, T, Building> {
    /// Open账目先锁完整正数请求，再调用固定Memory工厂；预算拒绝不申请。
    ///
    /// 前件：上层已核定本路径固定控制峰值并纳入E；此低层入口不证明完整
    /// 准入。尺寸已由Layout工厂核验；零申请不lock(0)，仍要求Open及账目
    /// 寿命。null/普通Err撤销Pending，成功形成owner后无失败地转为Live。
    /// 库内控制O(1)，平台申请/释放延迟无固定界；无公开回调、默认全局
    /// 分配器或未知panic映射。错误保持现有Error分类及空上下文。
    pub fn try_allocate(ledger: &'a ResourceLedger, layout: BufferLayout<T>) -> Result<Self> {
        Self::allocate_with(ledger, layout, OwnedBuffer::try_allocate)
    }

    /// 私有接缝：生产恒为上面的零大小固定函数项，测试可观察调用及故障。
    /// 不向外暴露Provider，不在成功结算阶段执行调用方回调。
    fn allocate_with(ledger: &'a ResourceLedger, layout: BufferLayout<T>, allocate: impl FnOnce(BufferLayout<T>) -> Result<OwnedBuffer<T, Building>>) -> Result<Self> {
        if ledger.snapshot().state != LedgerState::Open {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        if layout.allocation_bytes() == 0 {
            return Ok(Self { owner: allocate(layout)?, release: ReleaseAfterOwner { ledger, live: None } });
        }
        let pending = PendingGuard { ledger, pending: Some(ledger.lock(layout.allocation_bytes())?) };
        Self::settle(pending, allocate(layout))
    }

    /// 与真实取得/私有故障共用；Err不含owner，Pending guard安全撤回。
    /// Ok的owner已建立，complete后立即无失败地构成封闭组合。
    fn settle(pending: PendingGuard<'a>, allocation: Result<OwnedBuffer<T, Building>>) -> Result<Self> {
        match allocation {
            Ok(owner) => Ok(Self { owner, release: pending.complete() }),
            Err(error) => Err(error),
        }
    }

    /// 借出owner同一初始化事实；forget loan不影响事实，O(1)，无分配。
    pub fn loan(&mut self) -> LoanBuffer<'_, T> { self.owner.loan() }

    /// 按值封存，失败IIV连同完整原Building返回；两分支保留同一charge。
    /// O(1)，无申请/拷贝/释放/回调；不授予Checker或发布资格。
    pub fn freeze(self, expected_len: usize) -> core::result::Result<BudgetedBuffer<'a, T, Frozen>, (Error, Self)> {
        let Self { owner, release } = self;
        match owner.freeze(expected_len) {
            Ok(owner) => Ok(BudgetedBuffer { owner, release }),
            Err((error, owner)) => Err((error, Self { owner, release })),
        }
    }
}

#[cfg(test)]
#[path = "budgeted_contract.rs"]
mod contract;

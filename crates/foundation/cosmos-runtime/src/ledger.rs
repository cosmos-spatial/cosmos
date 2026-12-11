use core::cell::Cell;

use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};

use crate::{LedgerSnapshot, LedgerState};

mod charge;
mod entry_cost;

pub use charge::{LiveCharge, PendingCharge};
pub(crate) use charge::ResultChargePair;
pub use entry_cost::{resource_entry_control_cost, resource_entry_static_control_cost, preparation_extension_control_cost};

/// 唯一可修改的账目事实；仅在完整判断通过后整体写回。
#[derive(Clone, Copy)]
struct Book {
    state: LedgerState,
    borrowed: u64,
    exit: u64,
    used: u64,
    pending: u64,
    reserved: u64,
    high_water: u64,
    limit: u64,
}

/// 每次调用独立的固定大小数值账目，不拥有实际存储或准入权限。
///
/// 始终保持 B+U+P <= H <= R <= L、U >= E。U/P 是尚未显式消费的
/// 逻辑费用之和，丢弃或遗忘责任不减账；ClosedWithResult中U是包含
/// 移交结果的不可再支取历史量。唯一事实在一个私有 Cell 中；
/// 不可复制、默认构造或借出可变字段。无活跃费用借用时可原生移动。
/// Cell 使本值不具备 Sync；所有操作无分配、锁、IO、回调及资源 Drop。
pub struct ResourceLedger {
    book: Cell<Book>,
}

impl ResourceLedger {
    /// 核验 B/E/R/L 并建立 Open 账目，初始 U=E、P=0、H=B+E。
    ///
    /// 先受检 B+E，溢出返回 RepresentationCapacityExceeded；随后 R>L
    /// 或 B+E>R 返回 BudgetExceeded。错误上下文均为空，失败无外部副作用。
    /// 全零仅是合法数值账目；调用者仍须给出真实成本及预留依据，未知开销
    /// 不能填零。时间、额外空间 O(1)，无外部生命周期或并发前件。
    pub fn new(borrowed: u64, exit: u64, reserved: u64, limit: u64) -> Result<Self> {
        let initial = checked_add(borrowed, exit)
            .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
        if reserved > limit || initial > reserved {
            return Err(Error::new(ErrorCode::BudgetExceeded));
        }
        Ok(Self {
            book: Cell::new(Book {
                state: LedgerState::Open,
                borrowed,
                exit,
                used: exit,
                pending: 0,
                reserved,
                high_water: initial,
                limit,
            }),
        })
    }

    /// 返回固定值快照，不修改账目，也不授予支取或签发能力。
    ///
    /// 时间、额外空间 O(1)；无分配或重入点，快照不延长本账目借用。
    pub fn snapshot(&self) -> LedgerSnapshot {
        let book = self.book.get();
        LedgerSnapshot {
            state: book.state,
            borrowed: book.borrowed,
            exit: book.exit,
            used: book.used,
            pending: book.pending,
            reserved: book.reserved,
            high_water: book.high_water,
            limit: book.limit,
        }
    }

    /// 同账衔接入口固定准备、真实借用及全阶段预留。
    ///
    /// 仅在尚未支取过动态金额的 Open 账目上使用。一旦登记非零借用，其
    /// 数值保持；固定控制与总覆盖只可增加。任一拒绝不改变账目。
    /// 时间和空间 O(1)，不分配也不授予业务准入。
    pub fn extend_preparation(&self, borrowed: u64, exit: u64, reserved: u64) -> Result<()> {
        let mut book = self.book.get();
        let initial = checked_add(book.borrowed, book.exit)
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
        if book.state != LedgerState::Open || book.used != book.exit || book.pending != 0
            || book.high_water != initial
            || (book.borrowed != 0 && book.borrowed != borrowed) || exit < book.exit
        {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        let covered = checked_add(borrowed, exit)
            .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
        if reserved < covered || reserved < book.reserved || reserved > book.limit {
            return Err(Error::new(ErrorCode::BudgetExceeded));
        }
        book.borrowed = borrowed;
        book.exit = exit;
        book.used = exit;
        book.high_water = covered;
        book.reserved = reserved;
        self.book.set(book);
        Ok(())
    }

    /// 仅当 Open 且 P=0、U=E 时转为 Sealed，保留 B/E/R/H/L。
    ///
    /// 活跃、丢弃或遗忘的责任都会阻止封闭；二次封闭同样返回
    /// InternalInvariantViolation，错误时完整账目保持。时间、额外空间
    /// O(1)，无分配、回调或清理动作；成功不证明实际存储已正确释放。
    pub fn seal(&self) -> Result<()> {
        let mut book = self.book.get();
        if book.state != LedgerState::Open || book.pending != 0 || book.used != book.exit {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        book.state = LedgerState::Sealed;
        self.book.set(book);
        Ok(())
    }
}

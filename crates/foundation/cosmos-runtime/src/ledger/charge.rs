use cosmos_foundation::{Error, ErrorCode, Result};

use super::ResourceLedger;
use crate::LedgerState;

/// 与唯一来源账目绑定的一次 Pending 逻辑费用责任。
///
/// 私有字段仅在本模块签发，不可复制、克隆或默认构造；原生移动交接
/// 责任，借用阻止越过账目寿命及跨线程发送。无 Drop 自动减账，丢弃或
/// forget 后 P 继续占用并阻止 seal；本对象不拥有或取得物理存储。
#[must_use = "Pending 责任应在受审组合路径中显式 complete 或 cancel"]
pub struct PendingCharge<'a> {
    ledger: &'a ResourceLedger,
    bytes: u64,
}

/// 同来源同费用的一次 Live 逻辑责任，按值释放只减自己的费用。
///
/// 不可复制、克隆、默认构造或改源；借用和线程边界同 Pending。
/// 无 Drop 自动减账，丢弃或 forget 后 U 继续占用。本对象不证明物理
/// 存储存活或已释放，物理事实必须由后继受审 Owner 封闭维护。
#[must_use = "Live 责任应在实际存储交还后显式 release"]
pub struct LiveCharge<'a> {
    ledger: &'a ResourceLedger,
    bytes: u64,
}

pub(crate) type ResultChargePair<'a, 'l> = (&'a mut Option<LiveCharge<'l>>, &'a mut Option<LiveCharge<'l>>);

impl ResourceLedger {
    /// 库内唯一结果收口；先核完整来源、阶段、P及U等式，再消费两笔责任。
    ///
    /// control必须存在，payload仅零载荷可缺省。每笔责任须来自当前具体
    /// ledger；数值相同的另一对象不满足来源。全部算术受检，任何错误均
    /// 保留账目和两个Option；成功只改阶段，不release、不减U/H或执行
    /// 实际资源Drop。O(1)，无分配/回调；仅受审PreparedResult调用。
    pub(crate) fn close_with_result(
        &self, payload: &mut Option<LiveCharge<'_>>, control: &mut Option<LiveCharge<'_>>,
    ) -> Result<()> {
        let mut book = self.book.get();
        if book.state != LedgerState::Open || book.pending != 0 {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        let control_ref = match control.as_ref() {
            Some(control_ref) => control_ref,
            None => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
        };
        if !core::ptr::eq(control_ref.ledger, self) {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        let payload_q = match payload.as_ref() {
            Some(payload_ref) => {
                if !core::ptr::eq(payload_ref.ledger, self) {
                    return Err(Error::new(ErrorCode::InternalInvariantViolation));
                }
                payload_ref.bytes()
            }
            None => 0,
        };
        let control_q = control_ref.bytes();
        let subtotal = match book.exit.checked_add(payload_q) {
            Some(subtotal) => subtotal,
            None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
        };
        let expected = match subtotal.checked_add(control_q) {
            Some(expected) => expected,
            None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
        };
        if book.used != expected {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        // 以上是全部可失败步骤。LiveCharge没有Drop；消费只结束数值责任，
        // 实际两块仍由PreparedResult.owner唯一持有，紧接无失败地移交。
        let _ = payload.take();
        let _ = control.take();
        book.state = LedgerState::ClosedWithResult;
        self.book.set(book);
        Ok(())
    }

    /// 两份或三份共享结果的唯一收口。全部费用和来源核验成功前不消费任何责任。
    /// 每对费用依次为原载荷和共享控制，只有零载荷允许缺少费用责任。
    pub(crate) fn close_with_results<const N: usize>(&self, charges: [ResultChargePair<'_, '_>; N]) -> Result<()> {
        let invariant = || Error::new(ErrorCode::InternalInvariantViolation);
        let capacity = || Error::new(ErrorCode::RepresentationCapacityExceeded);
        let mut book = self.book.get();
        if book.state != LedgerState::Open || book.pending != 0 {
            return Err(invariant());
        }
        let mut expected = book.exit;
        for (payload, control) in &charges {
            let control = control.as_ref().ok_or_else(invariant)?;
            if !core::ptr::eq(control.ledger, self) {
                return Err(invariant());
            }
            expected = expected.checked_add(control.bytes()).ok_or_else(capacity)?;
            if let Some(payload) = payload.as_ref() {
                if !core::ptr::eq(payload.ledger, self) {
                    return Err(invariant());
                }
                expected = expected.checked_add(payload.bytes()).ok_or_else(capacity)?;
            }
        }
        if book.used != expected {
            return Err(invariant());
        }

        // 消费的是历史用量责任。各份实际载荷和控制块仍由原所有者持有。
        for (payload, control) in charges {
            let _ = payload.take();
            let _ = control.take();
        }
        book.state = LedgerState::ClosedWithResult;
        self.book.set(book);
        Ok(())
    }

    /// 在 Open 账目锁定正数 q，完整判断后一次写入 P 与高水位。
    ///
    /// 非 Open 或 q=0 返回 InternalInvariantViolation，先于预算判断；
    /// q 超过 R-(B+U+P) 返回 BudgetExceeded。失败保持全部旧值，成功
    /// 签发唯一借用责任。全程 O(1) 时间/额外空间，无分配、回调及重入点。
    pub fn lock(&self, bytes: u64) -> Result<PendingCharge<'_>> {
        let mut book = self.book.get();
        if book.state != LedgerState::Open || bytes == 0 {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        // 旧不变量证明全部非负部分和及差可表示；通过余量判断后新和也不超过 R。
        let total = book.borrowed + book.used + book.pending;
        if bytes > book.reserved - total {
            return Err(Error::new(ErrorCode::BudgetExceeded));
        }
        book.pending += bytes;
        book.high_water = book.high_water.max(total + bytes);
        self.book.set(book);
        Ok(PendingCharge { ledger: self, bytes })
    }
}

#[cfg(test)]
#[path = "shared_close_contract.rs"]
mod shared_close_contract;

impl<'a> PendingCharge<'a> {
    /// 返回本笔责任固定的正数 q，不修改账目或消费责任。
    ///
    /// 时间、额外空间 O(1)，无分配、panic 或外部调用；返回独立数值，
    /// 不延长来源账目寿命，也不签发新的费用责任或存储权限。
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// 在组合者实际取得对应存储并能接管后，消费 Pending 并建立 Live。
    ///
    /// 调用前件由受审库内组合路径维护，本类型不证明实际取得。P 中包含
    /// 本笔正数 q，U+q 不超过旧总占用，故两次精确运算均可表示；总量和 H
    /// 保持，不退费。O(1) 时间/额外空间，无外部调用或可失败步骤。
    pub fn complete(self) -> LiveCharge<'a> {
        let mut book = self.ledger.book.get();
        book.pending -= self.bytes;
        book.used += self.bytes;
        self.ledger.book.set(book);
        LiveCharge { ledger: self.ledger, bytes: self.bytes }
    }

    /// 未留存储或所有部分副作用已清理后，消费本笔 Pending 并退回 P。
    ///
    /// 禁止撤销仍存活的原始块；物理前件由组合者维护。P 至少含本笔 q，
    /// 故精确减法可表示，H 不回退。O(1) 时间/额外空间，无外部调用、
    /// 可失败步骤或 Drop 清理；不能把减账当作真实释放证据。
    pub fn cancel(self) {
        let mut book = self.ledger.book.get();
        book.pending -= self.bytes;
        self.ledger.book.set(book);
    }
}

impl LiveCharge<'_> {
    /// 返回本笔责任固定的正数 q，不修改账目或消费责任。
    ///
    /// 时间、额外空间 O(1)，无分配、panic 或外部调用；返回独立数值，
    /// 不延长来源账目寿命，也不签发新的费用责任或存储权限。
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// 对应实际存储已向所属分配设施交还后，消费本笔 Live 并减少 U。
    ///
    /// 必须先完成真实释放；所有权转移不满足本前件。U 至少含 E 与本笔 q，
    /// 因而相减后仍不小于 E，H 不回退。O(1) 时间/额外空间，无外部调用
    /// 或可失败步骤；不释放其他责任，也不执行实际分配器操作。
    pub fn release(self) {
        let mut book = self.ledger.book.get();
        book.used -= self.bytes;
        self.ledger.book.set(book);
    }
}

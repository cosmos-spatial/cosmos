use super::*;

/// 按 1 起始共同秩做有符号单点加和前缀查询。相等坐标只有一个槽。
pub(super) struct Tree<'l>(BudgetedScratch<'l,i128>);

impl<'l> Tree<'l> {
    pub(super) fn new(ledger:&'l ResourceLedger, n:usize, cancel:CancellationToken<'_>) -> Result<Self> {
        Ok(Self(filled(ledger,n.checked_add(1).ok_or_else(capacity_error)?,0,cancel)?))
    }

    /// 非零下标每步至少越过一个二进制位，循环次数受 usize 位宽限制。
    pub(super) fn add(&mut self, mut pos:usize, delta:i128) -> Result<()> {
        let slots = self.0.as_mut_slice();
        require(pos>0 && pos<slots.len())?;
        while pos<slots.len() {
            slots[pos] = slots[pos].checked_add(delta).ok_or_else(capacity_error)?;
            pos = pos.checked_add(pos & pos.wrapping_neg()).ok_or_else(capacity_error)?;
        }
        Ok(())
    }

    pub(super) fn prefix(&self, mut end:usize) -> Result<i128> {
        let mut total = 0i128;
        let slots = self.0.as_slice();
        require(end<slots.len())?;
        while end>0 {
            total = total.checked_add(slots[end]).ok_or_else(capacity_error)?;
            end &= end-1;
        }
        Ok(total)
    }
}

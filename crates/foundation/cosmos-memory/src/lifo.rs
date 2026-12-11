use cosmos_foundation::{Error, Result};
use crate::LoanBuffer;

/// 固定容量LIFO；条目数就是owner的唯一初始化长度，没有第二份计数。
///
/// 不取得/释放容量，无Drop回写、增长或原始可写条目导出。活跃借用阻止
/// owner冲突访问；并发权限由Rust独占借用控制，空表不证明遍历完成。
pub struct Lifo<'a> {
    loan: LoanBuffer<'a, u64>,
}

impl<'a> Lifo<'a> {
    /// 消费loan并清空旧前缀；O(1)，不擦尾、不释放、不扣账。
    /// 失败完整归还loan；在私有前缀不变量下truncate(0)恒成功。
    pub fn prepare(mut loan: LoanBuffer<'a, u64>) -> core::result::Result<Self, (Error, LoanBuffer<'a, u64>)> {
        match loan.truncate(0) {
            Ok(()) => Ok(Self { loan }),
            Err(error) => Err((error, loan)),
        }
    }

    /// 精确条目数，O(1)。
    pub fn len(&self) -> usize { self.loan.len() }
    /// 完整保留容量，O(1)。
    pub fn capacity(&self) -> usize { self.loan.capacity() }
    /// 当前没有待取条目，O(1)，不说明活动任务已经完成。
    pub fn is_empty(&self) -> bool { self.loan.is_empty() }
    /// 可追加条目数；初始化前缀不超过容量，差有定义，O(1)。
    pub fn remaining(&self) -> usize { self.capacity() - self.len() }
    /// 先写值再更新owner长度；满表返回容量错误且原状保持，O(1)。
    pub fn push(&mut self, value: u64) -> Result<()> { self.loan.append(value) }

    /// 按后入先出转交末值；空表None，非空先读取再缩前缀，O(1)。
    /// 无分配、回调或Drop回写；缩短不释放容量或降低费用。
    pub fn pop(&mut self) -> Result<Option<u64>> {
        if self.loan.is_empty() { return Ok(None); }
        let index = self.loan.len() - 1;
        let value = self.loan.read(index)?;
        self.loan.truncate(index)?;
        Ok(Some(value))
    }

    /// 放弃全部待取条目；O(1)，无申请/释放，不形成完整阴性或成功证明。
    pub fn abandon(&mut self) -> Result<()> { self.loan.truncate(0) }
}

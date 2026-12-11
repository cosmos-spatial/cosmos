//! 顺序复用的定宽算术暂存。

use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::FieldStorage;

/// 共享系数原语的工作区。六个有理暂存和八个自然数工作槽独占借用同一字区，顺序使用。
/// width 是持久系数单幅值容量，temporary_width 独立限定中间结果及原语工作区。
pub struct Workspace<'a, 'c> {
    pub(crate) width: usize,
    pub(crate) storage: FieldStorage<'a, 6>,
    pub(crate) cancel: CancellationToken<'c>,
}

impl<'a, 'c> Workspace<'a, 'c> {
    /// 受检的临时字区字数，另外计量调用框架与所有同时活跃的系数表。
    pub fn words(temporary_width: usize) -> Result<usize> {
        FieldStorage::<6>::words([temporary_width; 6], temporary_width)
    }

    /// 预检并借出工作区。无分配，O(1)，短区与取消直接返回。
    pub fn new(
        storage: &'a mut [u32],
        width: usize,
        temporary_width: usize,
        cancel: CancellationToken<'c>,
    ) -> Result<Self> {
        crate::dense::observe(cancel)?;
        crate::Polynomial::words(0, width)?;
        Ok(Self {
            width,
            storage: FieldStorage::from_buffer(storage, [temporary_width; 6], temporary_width)?,
            cancel,
        })
    }
}

pub(crate) fn table<'a>(
    buffer: &mut &'a mut [u32],
    slots: usize,
    ws: &Workspace<'_, '_>,
) -> Result<crate::Polynomial<'a>> {
    let n = crate::Polynomial::words(slots, ws.width)?;
    let (head, rest) = core::mem::take(buffer).split_at_mut_checked(n).ok_or_else(crate::dense::short)?;
    *buffer = rest;
    crate::Polynomial::new(head, slots, ws.width, ws.cancel)
}

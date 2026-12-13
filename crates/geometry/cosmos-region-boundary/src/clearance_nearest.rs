//! 按输入前缀保留全部并列最小项。候选只含下标与类别，签发须逐个对照原目标。

use crate::ClearanceFootKind::{self as Kind, *};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferElement, BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

type Item = (u32, Kind);

/// 与原号表及逐目标状态表共用的足点类别。其余字节不表示任何类别。
pub fn kind_code(kind: Kind) -> u8 {
    match kind {
        Point => 0, Start => 1, End => 2, SegmentInterior => 3,
        Radial => 4, BothEndpoints => 5, WholeSupport => 6,
    }
}

pub fn read_kind(code: u8) -> Option<Kind> {
    Some(match code {
        0 => Point, 1 => Start, 2 => End, 3 => SegmentInterior,
        4 => Radial, 5 => BothEndpoints, 6 => WholeSupport, _ => return None,
    })
}

fn encode((id, kind): Item) -> u64 {
    u64::from(kind_code(kind)) << 32 | u64::from(id)
}

/// 固定编码。低位是完整的 u32 原下标，其余位只能是七种具名类别。
pub fn decode(word: u64) -> Option<Item> {
    let kind = read_kind(u8::try_from(word >> 32).ok()?)?;
    Some(((word & u64::from(u32::MAX)) as u32, kind))
}

/// @brief 前缀扫描产生全部最近来源的冻结候选，严格更近时淘汰整个旧前缀的并列者。
/// @pre 非空。类别和距离回调绑定同一源点与同一原目标切片，数值区顺序独占。
/// @post 按原序输出，重复目标的不同出现各自保留。取消或比较失败不返回候选。
/// @complexity N 个目标，N−1 次距离比较，N 个 u64 暂存，K 个 u64 输出。无排序。
pub fn build<'l>(
    count: u32, mut feature: impl FnMut(u32) -> Result<Kind>,
    compare: impl FnMut(Item, Item) -> Result<Ordering>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    build_present(count, |i| feature(i).map(Some), compare, ledger, cancel)
}

/// @brief 至少一个非空支撑缓冲的原序前缀。空材料不进入任何前缀的最小项。
/// @pre 回调仅对空材料给出 None。比较绑定相同源点和原号，按截断后的实际净距排序。
/// @post 冻结候选仅编码原号与类别，不签发核验结论。失败无部分候选。
/// @complexity M 个输入有 N 个非空时比较 N−1 次。沿用 M 项暂存和 K 项输出。
pub fn build_present<'l>(
    count: u32, mut feature: impl FnMut(u32) -> Result<Option<Kind>>,
    mut compare: impl FnMut(Item, Item) -> Result<Ordering>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    prefix(count, |i, best| {
        let Some(kind) = feature(i)? else { return Ok(None); };
        let current = (i, kind);
        let order = match best {
            Some(previous) => compare(current,previous)?,
            None => Equal,
        };
        Ok(Some((current,encode(current),order)))
    }, ledger, cancel)
}

/// @brief 提出同一行程的所有最近原号。首个保留项没有比较基准，严格排除的原号不参与排名。
/// @pre 回调绑定同一切片。仅在已证严格更远时返回 None，已验零距仍须返回 Some。
/// @post 仅交付原号，保留重复出现。比较或申请失败时归还全部未发布存储。
/// @complexity N 个目标保留 L 个，非空时 L−1 次跨来源比较。暂存 N 个 u32，输出每个获胜来源一个 u32。
pub fn path_sources<'l, K: Copy>(
    count: u32, mut measure: impl FnMut(u32,Option<K>) -> Result<Option<(K,Ordering)>>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l,u32,Frozen>> {
    prefix(count, |i,best| {
        Ok(measure(i,best)?.map(|(value,order)| (value,i,order)))
    },ledger,cancel)
}

// 两种来源查询只共享前缀规则。排名所需的临时值 K 和对外交付的编码 T 各有独立寿命。
fn prefix<'l,K: Copy,T: BufferElement>(
    count: u32, mut next: impl FnMut(u32,Option<K>) -> Result<Option<(K,T,Ordering)>>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l,T,Frozen>> {
    observe(cancel)?;
    if count == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let mut scratch = BudgetedScratch::<T>::try_allocate(ledger, count as usize)?;
    let mut best = None;
    let mut len = 0;
    for i in 0..count {
        observe(cancel)?;
        let Some((item,word,order)) = next(i,best)? else { continue; };
        if best.is_none() || order == Less {
            best = Some(item);
            len = 0;
        } else if order == Greater {
            continue;
        }
        // 旧并列项在有效前缀之外，不读取也不复制。每次至多延长一项。
        if let Some(slot) = scratch.as_mut_slice().get_mut(len) {
            *slot = word;
        } else {
            scratch.push(word)?;
        }
        len += 1;
    }
    if len == 0 { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let layout = BufferLayout::for_capacity(len as u64)?;
    let mut out = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = out.loan();
        for &word in &scratch.as_slice()[..len] {
            observe(cancel)?;
            loan.append(word)?;
        }
    }
    out.freeze(len).map_err(|(error, _)| error)
}

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

//! 多目标净距事件的排序和冻结候选。只读回调不转移来源数据的所有权。
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::try_sort;
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

/// 原目标号及该目标已核验分段中的切点号。相同位置不能折叠出现。
#[derive(Clone, Copy)]
pub struct Id {
    pub target: u32,
    pub local: u8,
}

/// @brief 生成完整出现序列。两端按输入原序全列，仅对内部出现按实值和原序号排序。
/// @pre 身份来自同一次借用。length 给出含两端的局部长度，compare 只读已验行。
/// @post 不改动单对结果。比较或存储失败即放弃整份序列，候选由调用方独立核销。
/// @complexity N 个目标、J 个内部出现。O(N+J log(J+1)) 时间，2N+J 个编号。
pub fn order<'l>(
    targets: usize, interior: usize, length: impl Fn(usize) -> Result<u8>,
    mut compare: impl FnMut(Id, Id) -> Result<Ordering>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, Id>> {
    let n = u32::try_from(targets).map_err(|_| capacity_error())?;
    let end = targets.checked_add(interior).ok_or_else(capacity_error)?;
    let count = end.checked_add(targets).ok_or_else(capacity_error)?;
    let mut ids = BudgetedScratch::try_allocate(ledger, count)?;
    for target in 0..n {
        observe(cancel)?;
        ids.push(Id { target, local: 0 })?;
    }
    for target in 0..n {
        observe(cancel)?;
        let last = length(target as usize)?.checked_sub(1).ok_or_else(rejected)?;
        require(last != 0)?;
        for local in 1..last { ids.push(Id { target, local })?; }
    }
    require(ids.as_slice().len() == end)?;
    for target in 0..n {
        observe(cancel)?;
        let local = length(target as usize)?.checked_sub(1).ok_or_else(rejected)?;
        ids.push(Id { target, local })?;
    }
    try_sort(&mut ids.as_mut_slice()[targets..end], |&a, &b| {
        observe(cancel)?;
        Ok(compare(a, b)?.then(a.target.cmp(&b.target)))
    })?;
    Ok(ids)
}

#[derive(Clone, Copy, Default)]
struct Tally {
    less: u32,
    equal: u32,
}

impl Tally {
    fn count(&mut self, sign: Option<Ordering>) -> Option<&mut u32> {
        match sign {
            Some(Less) => Some(&mut self.less),
            Some(Equal) => Some(&mut self.equal),
            Some(Greater) | None => None,
        }
    }

    fn replace(&mut self, before: Option<Ordering>, value: Option<Ordering>) -> Result<()> {
        if let Some(n) = self.count(before) { *n = n.checked_sub(1).ok_or_else(rejected)?; }
        if let Some(n) = self.count(value) { *n = n.checked_add(1).ok_or_else(capacity_error)?; }
        Ok(())
    }

    fn word(self) -> u64 { (u64::from(self.less) << 32) | u64::from(self.equal) }
}

fn pack(index: u32, at: Ordering, after: Option<Ordering>) -> u64 {
    let code = |s| match s { Less => 0u64, Equal => 1, Greater => 2 };
    (u64::from(index) << 32) | code(at) | (after.map_or(3, code) << 2)
}

/// @brief 按行程分组写入参数、变动范围、点与右开区间计数，随后写各来源的稀疏变动。
/// @pre group 提供首索引、只读出现及该组参数编码，row 依次给出左区间、本点、右区间。
/// @post 仅产生待核验的冻结候选。失败归还该调用所有暂存，不交付部分结果。
/// @complexity H 组、K 次出现。O(H+K) 时间，(width+4)H+K 个 u64，额外常数控制。
pub fn build<'l, 'a, W: AsRef<[u64]>>(
    groups: usize, occurrences: usize, width: usize,
    group: impl Fn(usize) -> Result<(usize, &'a [Id], W)>,
    row: impl Fn(Id) -> Result<(Option<Ordering>, Ordering, Option<Ordering>)>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    observe(cancel)?;
    let header = width.checked_add(4).ok_or_else(capacity_error)?;
    let heads = groups.checked_mul(header).ok_or_else(capacity_error)?;
    let count = heads.checked_add(occurrences).ok_or_else(capacity_error)?;
    let layout = BufferLayout::for_capacity(u64::try_from(count).map_err(|_| capacity_error())?)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        let mut incoming = Tally::default();
        for i in 0..groups {
            observe(cancel)?;
            let (begin, ids, value) = group(i)?;
            let (mut at, mut after) = (incoming, incoming);
            for &id in ids {
                observe(cancel)?;
                let (before, point, right) = row(id)?;
                at.replace(before, Some(point))?;
                after.replace(before, right)?;
            }
            require(value.as_ref().len() == width)?;
            for &word in value.as_ref() { loan.append(word)?; }
            loan.append(u64::try_from(begin).map_err(|_| capacity_error())?)?;
            loan.append(u64::try_from(ids.len()).map_err(|_| capacity_error())?)?;
            loan.append(at.word())?;
            loan.append(after.word())?;
            incoming = after;
        }
        require(incoming.word() == 0 && loan.len() == heads)?;
        for i in 0..groups {
            observe(cancel)?;
            for &id in group(i)?.1 {
                observe(cancel)?;
                let (_, point, right) = row(id)?;
                loan.append(pack(id.target, point, right))?;
            }
        }
        require(loan.len() == count)?;
    }
    buffer.freeze(count).map_err(|(error, _)| error)
}

fn capacity_error() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn rejected() -> Error { Error::new(ErrorCode::CandidateRejected) }
fn require(ok: bool) -> Result<()> { if ok { Ok(()) } else { Err(rejected()) } }
fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

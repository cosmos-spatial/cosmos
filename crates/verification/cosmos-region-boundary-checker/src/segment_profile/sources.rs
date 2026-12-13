//! 同一有向行程下，以原始目标序号表示全部最近来源。仅排名的值域由路径决定。

use super::{ClearanceSupport,screen::{Path,Screen}};
use crate::clearance_bounds::Source as SourceControl;
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use core::{cmp::Ordering::{self,Equal,Greater}, mem::{size_of,size_of_val}};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer, SharedBuffer};
use cosmos_region_boundary::clearance_nearest;
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

/// 对原切片的不可变借用。原号按升序保留，重复目标不合并。
pub struct Sources<'a,S> {
    source: S,
    targets: &'a [ClearanceSupport],
    ids: SharedBuffer<u32>,
}

impl<S: Copy> Sources<'_,S> {
    pub fn source(&self) -> S { self.source }
    pub fn len(&self) -> usize { self.ids.len() }
    pub fn is_empty(&self) -> bool { self.ids.is_empty() }

    /// 按结果序号取得原输入下标和对应目标。无分配，无隐藏求解。
    pub fn get(&self, index: usize) -> Option<(u32,ClearanceSupport)> {
        let id = *self.ids.as_slice().get(index)?;
        Some((id,*self.targets.get(id as usize)?))
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32,ClearanceSupport)> + '_ {
        self.ids.as_slice().iter().map(|&id| (id,self.targets[id as usize]))
    }

    /// 仅在显式单对查询中计量本表借用。空项不进入任何几何运算。
    pub(super) fn selection(
        &self, index: usize, cancel: CancellationToken<'_>,
    ) -> Result<Option<(ClearanceSupport,u64)>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let Some((_,target)) = self.get(index) else {
            observe_at(cancel,ErrorStage::Commit)?;
            return Ok(None);
        };
        observe_at(cancel,ErrorStage::ResourceAdmission)?;
        let bytes = borrowed(self.targets,cancel)?.checked_add(self.ids.allocation_bytes())
            .and_then(|n| n.checked_add(size_of_val(self) as u64)).ok_or_else(capacity_error)?;
        Ok(Some((target,bytes)))
    }
}

pub(super) fn borrowed(targets: &[ClearanceSupport], cancel: CancellationToken<'_>) -> Result<u64> {
    let bytes = size_of_val(targets).checked_add(cancel.borrowed_state_bytes()).ok_or_else(capacity_error)?;
    u64::try_from(bytes).map_err(|_| capacity_error())
}

/// 实现只负责在相同原行程上取得一个已核验的最小值、比较两个最小值。
/// 每份值按原目标独立形成，不包含可能失效的局部行号。
pub(super) trait Rank<'a,'l,'c>: Sized {
    type Source: Path;
    type Value: Copy;
    fn new(
        source: Self::Source, targets: &'a [ClearanceSupport], ledger: &'l ResourceLedger, cancel: CancellationToken<'c>,
    ) -> Result<Self>;
    fn minimum(&mut self, index: usize) -> Result<Self::Value>;
    fn compare(&mut self, x: Self::Value, y: Self::Value) -> Result<Ordering>;
}

/// @brief 逆序逐个原号对照一个待证最小值，不采信生成侧的保留与淘汰记录。
/// @pre screen 与单对操作绑定同一原输入，ids 仅为未经信任的冻结候选。
/// @post 排除更小项、伪并列、漏项、重复、乱序及越界。错误或取消不发布。
/// @complexity 每个原号核对一次筛选。L 个保留项各核对一次单对，跨来源比较 L−1 次。
pub(super) fn verify<'a,'l,'c,R: Rank<'a,'l,'c>>(
    rank: &mut R, screen: &Screen<'_>, mut ids: &[u32], cancel: CancellationToken<'c>,
) -> Result<()> {
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel,stage)?;
    let count = screen.len();
    require(ids.len() <= count)?;
    let first = *ids.first().ok_or_else(rejected)? as usize;
    require(!screen.excludes(first)?)?;
    let reference = rank.minimum(first)?;
    for i in (0..count).rev() {
        observe_at(cancel,stage)?;
        let present = match ids.last() {
            Some(&id) => {
                require(id as usize <= i)?;
                id as usize == i
            }
            None => false,
        };
        // 至少一个实现上界的真实点对不会被排除。逆序只在有严格证明时略过
        // 非最小项，且该原号不得出现在冻结结果中。参照已单独核过。
        if i != first && screen.excludes(i)? {
            require(!present)?;
            continue;
        }
        let order = if i == first {
            Equal
        } else {
            let other = rank.minimum(i)?;
            rank.compare(reference,other)?
        };
        require(order != Greater && (order == Equal) == present)?;
        if present { ids = ids.split_last().ok_or_else(rejected)?.1; }
    }
    require(ids.is_empty())
}

pub(super) fn publish<'a,'l,'c,R: Rank<'a,'l,'c>>(
    source: R::Source, targets: &'a [ClearanceSupport], count: u32, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>, before_commit: impl FnOnce(),
) -> Result<Option<Sources<'a,R::Source>>> {
    if targets.is_empty() {
        ledger.seal()?;
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        return Ok(None);
    }
    let result = prepare::<R>(source,targets,count,ledger,cancel).and_then(|prepared| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        let ids = prepared.finish_for_return().map_err(|(error,_)| error)?;
        Ok(Some(Sources { source, targets, ids }))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'a,'l,'c,R: Rank<'a,'l,'c>>(
    source: R::Source, targets: &'a [ClearanceSupport], count: u32, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
) -> Result<PreparedResult<'l,u32>> {
    let screen = Screen::new(source,targets,cancel)?;
    let candidate = {
        let mut rank = R::new(source,targets,ledger,cancel)?;
        let stage = ErrorStage::CandidateConstruction;
        observe_at(cancel,stage)?;
        let table = clearance_nearest::path_sources(
            count,|i,best| {
                if screen.excludes(i as usize)? { return Ok(None); }
                let value = rank.minimum(i as usize)?;
                let order = match best {
                    None => Equal,
                    Some(previous) => rank.compare(value,previous)?,
                };
                Ok(Some((value,order)))
            },ledger,cancel,
        ).map_err(cancel_at(stage))?;
        verify(&mut rank,&screen,table.as_slice(),cancel)
            .map_err(cancel_at(ErrorStage::CandidateValidation))?;
        table
    };
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    candidate.try_prepare_shared().map_err(|(error,_)| error)
}

pub(super) fn controls<'a,'l,'c,R: Rank<'a,'l,'c>>(outer: u64) -> Result<u64> {
    // 每条路径的受控数值空间由入口计入。这里另计原号暂存及冻结载荷。
    let extra = size_of::<(
        [Result<Screen<'_>>; 6], [SourceControl; 4], [[i32; 2]; 20], [i128; 30],
        [Result<Option<Sources<'a,R::Source>>>; 8], [Result<R>; 4],
        [Result<BudgetedScratch<'_,u32>>; 8], [BufferLayout<u32>; 4], [LoanBuffer<'_,u32>; 4],
        [Result<BudgetedBuffer<'_,u32,Building>>; 4], [Result<BudgetedBuffer<'_,u32,Frozen>>; 6],
        [Result<PreparedResult<'_,u32>>; 5], [Option<R::Value>; 32], [ClearanceSupport; 16],
        [Error; 28], [usize; 144], [u64; 64], [CancellationToken<'_>; 24],
    )>() as u64;
    let resource = resource_entry_control_cost::<u32>()?;
    [outer,extra,resource,resource,shared_result_control_cost::<u32>()?]
        .into_iter().try_fold(0u64,|a,b| a.checked_add(b).ok_or_else(capacity_error))
}

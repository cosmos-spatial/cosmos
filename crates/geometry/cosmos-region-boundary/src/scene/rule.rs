use super::{CancellationToken, Result, SceneRequirement, capacity, observe};
use core::cmp::Ordering::{self, Greater, Less};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 按本次输入位置声明规则。None 应用于所有不同对象对，仅用于对称条件。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneRule {
    pub pair: Option<[u32; 2]>,
    pub requirement: SceneRequirement,
}

fn key(rule: SceneRule) -> Option<[u32; 2]> {
    rule.pair.map(|[a, b]| [a.min(b), a.max(b)])
}

/// 全批规则在前，每个无序指定对内按原规则号排列。方向始终读取原规则。
/// 时间 O(Q log(Q+1))，受控暂存 O(Q)，取消时不交付索引。
pub fn index_rules<'l>(
    rules: &[SceneRule], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, u32>> {
    let mut ids = BudgetedScratch::try_allocate(ledger, rules.len())?;
    for i in 0..rules.len() {
        observe(cancel)?;
        ids.push(u32::try_from(i).map_err(|_| capacity())?)?;
    }
    let order = |i: u32| (key(rules[i as usize]), i);
    try_sort(ids.as_mut_slice(), |&a, &b| { observe(cancel)?; Ok(order(a).cmp(&order(b))) })?;
    Ok(ids)
}

/// 合并指定对和闭盒扫描结果的同号项。仅返回有意义的前缀长度。
pub fn sort_pairs(pairs: &mut [[u32; 2]], cancel: CancellationToken<'_>) -> Result<usize> {
    try_sort(pairs, |a, b| { observe(cancel)?; Ok(a.cmp(b)) })?;
    let mut len = 0;
    for i in 0..pairs.len() {
        observe(cancel)?;
        if len == 0 || pairs[len - 1] != pairs[i] {
            pairs[len] = pairs[i];
            len += 1;
        }
    }
    Ok(len)
}

/// 与原号升序一致的两侧事实，方向 0 表示第一件包含第二件。
#[derive(Clone, Copy)]
pub struct Facts {
    pub contact: bool,
    pub common_area: bool,
    pub covers: [bool; 2],
    pub inside: [bool; 2],
}

/// @brief 判定规则是否违反。order 是所用精确距离相对限值的次序，空侧无距离。
/// @pre 正包覆余量比较两真边界，净距比较两闭材料。方向按规则原号而非行序。
/// @post 返回 true 才列为冲突。两类下限均接受等号。常数操作不保存借用。
pub fn select(rule: SceneRule, facts: Facts, order: Option<Ordering>) -> bool {
    use SceneRequirement::*;
    let side = usize::from(rule.pair.is_some_and(|[a, b]| a > b));
    match rule.requirement {
        Clearance(_) => order == Some(Less),
        Disjoint => facts.contact,
        NoCommonInterior => facts.common_area,
        Covers(margin) => !facts.covers[side] || margin != 0 && order == Some(Less),
        ContainsInInterior => !facts.inside[side],
    }
}

/// 指定的对象对即使在邻域外也保留，普通对按闭阈值或真实违规保留。
pub fn retain(order: Option<Ordering>, named: bool, conflicts: usize) -> bool {
    named || conflicts > 0 || order.is_some_and(|v| v != Greater)
}

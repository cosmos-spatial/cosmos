use super::{kind::Effect, shells::Shells, slots::{MISSING, add, filled}, super::PublishedRegion};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

const VISITS_PER_SOURCE: usize = 64;
const MAX_WINDOW: usize = 256;
const MAX_LOCAL_SHELLS: usize = 32;

/// 从同一对不可变壳得到的完整集合关系。每个右壳至多属于一个左壳。
/// 集合关系只在本次检查、迁移与冻结期间存活，编号以实际来源为域。
pub(super) struct Plan<'l, 'a> {
    inputs: [&'a PublishedRegion; 2],
    ledger: &'l ResourceLedger,
    pub(super) layers: [Shells<'l>; 2],
    deleted: BudgetedScratch<'l, bool>,
    owner: BudgetedScratch<'l, usize>,
    local: Option<[BudgetedScratch<'l, usize>; 2]>,
    pub(super) materials: usize,
    pub(super) holes: usize,
}

/// 保留未决壳和覆盖其所有闭盒邻接的原右壳，绑定实际调用的左右区域与账目。
pub(crate) struct LocalDomain<'p, 'a, 'l> {
    inputs: [&'a PublishedRegion; 2],
    ledger: &'l ResourceLedger,
    walks: [&'p [usize]; 2],
}

impl<'p, 'a, 'l> LocalDomain<'p, 'a, 'l> {
    pub(crate) fn inputs(&self) -> [&'a PublishedRegion; 2] { self.inputs }
    pub(crate) fn ledger(&self) -> &'l ResourceLedger { self.ledger }
    pub(crate) fn walks(&self) -> [&'p [usize]; 2] { self.walks }
}

impl<'l, 'a> Plan<'l, 'a> {
    /// @brief 完整证明每个源左壳应保留或移除，以及源右壳是否形成某个存活壳的孔。
    /// @pre 两份冻结线弧输入，经双弧和同侧分离验收。使用调用独占受控账目。
    /// @return 超出壳形、有效算术、稀疏性许可或严格关系不明时回退，实际错误原样返回。
    /// @complexity A 个左壳、B 个右壳、K 个实窗口访问，O((A+B) log(B+1)+K) 次定宽操作，
    /// 空间 O(A+B)。K 大于 64(A+B) 或单窗口超过 256 项时停止专用证明。
    pub(super) fn certify(
        inputs: [&'a PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Option<Self>> {
        let sources = inputs.map(PublishedRegion::payload);
        if !sources.iter().all(Shells::admits) { return Ok(None); }
        let Some(left) = Shells::read(&sources[0], false, ledger, cancel)? else { return Ok(None); };
        let Some(right) = Shells::read(&sources[1], true, ledger, cancel)? else { return Ok(None); };
        let index = Index::build(&right, ledger, cancel)?;
        index.verify(&right, cancel)?;
        let mut deleted = filled(ledger, left.len(), false, cancel)?;
        let mut owner = filled(ledger, right.len(), MISSING, cancel)?;
        let mut visits = 0;
        let limit = add(left.len(), right.len())?.checked_mul(VISITS_PER_SOURCE).ok_or_else(capacity_error)?;
        let mut materials = left.len();
        let mut uncertain = BudgetedScratch::try_allocate(ledger, left.len().min(MAX_LOCAL_SHELLS))?;
        for (id, shell) in left.shells.as_slice().iter().enumerate() {
            observe(cancel)?;
            let [x, y] = shell.bounds;
            let window = index.window(x)?;
            visits = add(visits, window.len())?;
            if window.len() > MAX_WINDOW || visits > limit { return Ok(None); }
            let mut unresolved = false;
            let mut removed = false;
            for entry in window {
                observe(cancel)?;
                let drill = right.get(entry.id)?;
                let [u, v] = drill.bounds;
                if separated(x, u) || separated(y, v) { continue; }
                match shell.effect(drill)? {
                    Effect::Separate => {}
                    Effect::Hole => {
                        let hole = &mut owner.as_mut_slice()[entry.id];
                        require(*hole == MISSING)?;
                        *hole = id;
                    }
                    Effect::Delete => {
                        require(!removed)?;
                        removed = true;
                    }
                    Effect::Unresolved => unresolved = true,
                    Effect::Contact => return Ok(None),
                }
            }
            if unresolved {
                // 单左壳无可剥离的另一壳，沿原通用途径。
                if left.len() == 1 || uncertain.as_slice().len() == MAX_LOCAL_SHELLS { return Ok(None); }
                uncertain.push(id)?;
            }
            if removed || unresolved {
                deleted.as_mut_slice()[id] = true;
                materials -= 1;
            }
        }
        let mut holes = 0;
        for id in owner.as_mut_slice() {
            observe(cancel)?;
            if *id == MISSING { continue; }
            if uncertain.as_slice().binary_search(id).is_ok() {
                // 保留左祖壳及其已证孔使用同一次局部真实差集。不能在直接子结果重复发布孔。
                *id = MISSING;
            } else {
                require(deleted.as_slice().get(*id) == Some(&false))?;
                holes += 1;
            }
        }
        let local = if uncertain.as_slice().is_empty() {
            None
        } else {
            let Some(neighbors) = index.local_neighbors(&left, &right, uncertain.as_slice(), ledger, cancel)?
                else { return Ok(None); };
            Some([uncertain, neighbors])
        };
        Ok(Some(Self { inputs, ledger, layers: [left, right], deleted, owner, local, materials, holes }))
    }

    pub(super) fn local(&self) -> Option<LocalDomain<'_, 'a, 'l>> {
        self.local.as_ref().map(|walks| LocalDomain {
            inputs: self.inputs, ledger: self.ledger, walks: walks.each_ref().map(BudgetedScratch::as_slice),
        })
    }

    pub(super) fn material(&self, side: usize, walk: usize) -> Result<Option<usize>> {
        match side {
            0 => Ok((!*self.deleted.as_slice().get(walk).ok_or_else(rejected)?).then_some(walk)),
            1 => {
                let owner = *self.owner.as_slice().get(walk).ok_or_else(rejected)?;
                Ok((owner != MISSING).then_some(owner))
            }
            _ => Err(rejected()),
        }
    }
}

pub(super) fn separated([lo, hi]: [i64; 2], [a, b]: [i64; 2]) -> bool { hi < a || b < lo }

#[derive(Clone, Copy)]
struct Entry { id: usize, lo: i64, max_hi: i64 }

struct Index<'l>(BudgetedScratch<'l, Entry>);

impl<'l> Index<'l> {
    fn build(drills: &Shells<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let mut entries = BudgetedScratch::try_allocate(ledger, drills.len())?;
        for (id, drill) in drills.shells.as_slice().iter().enumerate() {
            observe(cancel)?;
            let [lo, hi] = drill.bounds[0];
            entries.push(Entry { id, lo, max_hi: hi })?;
        }
        try_sort(entries.as_mut_slice(), |a, b| {
            observe(cancel)?;
            Ok((a.lo, a.id).cmp(&(b.lo, b.id)))
        })?;
        let mut running = i64::MIN;
        for entry in entries.as_mut_slice() {
            observe(cancel)?;
            running = running.max(entry.max_hi);
            entry.max_hi = running;
        }
        Ok(Self(entries))
    }

    /// 核对原横盒覆盖和置换。相同 lo 以源号严格递增，结合个数排除重复和遗漏。
    /// 前缀只需保持单调且覆盖所有已见上界，允许保守增加扫描。
    fn verify(&self, drills: &Shells<'_>, cancel: CancellationToken<'_>) -> Result<()> {
        let mut previous = None;
        let mut prev_hi = i64::MIN;
        require(self.0.as_slice().len() == drills.len())?;
        for &Entry { id, lo, max_hi } in self.0.as_slice() {
            observe(cancel)?;
            let [left, right] = drills.get(id)?.bounds[0];
            require(lo == left && max_hi >= right && max_hi >= prev_hi)?;
            require(previous.is_none_or(|key| key < (lo, id)))?;
            previous = Some((lo, id));
            prev_hi = max_hi;
        }
        Ok(())
    }

    /// 两侧开排除条件严格小于/大于，整数盒端点相等的钻必进入窗口。
    fn window(&self, [lo, hi]: [i64; 2]) -> Result<&[Entry]> {
        let index = self.0.as_slice();
        let a = index.partition_point(|e| e.max_hi < lo);
        let b = index.partition_point(|e| e.lo <= hi);
        require(a <= b)?;
        require(a == 0 || index[a - 1].max_hi < lo)?;
        require(b == index.len() || index[b].lo > hi)?;
        Ok(&index[a..b])
    }

    /// 每个未决左壳的全部候选都参与通用差集。排序去重后重新扫每个窗口，
    /// 独立核对所有闭盒命中仍有稠密右序号，不允许漏掉一个先前已证的孔壁。
    fn local_neighbors(
        &self, left: &Shells<'_>, right: &Shells<'_>, ids: &[usize],
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Option<BudgetedScratch<'l, usize>>> {
        let mut neighbors = BudgetedScratch::try_allocate(ledger, right.len().min(MAX_LOCAL_SHELLS))?;
        for &id in ids {
            let [x, y] = left.get(id)?.bounds;
            for entry in self.window(x)? {
                observe(cancel)?;
                let [u, v] = right.get(entry.id)?.bounds;
                if separated(x, u) || separated(y, v) || neighbors.as_slice().contains(&entry.id) { continue; }
                if neighbors.as_slice().len() == MAX_LOCAL_SHELLS { return Ok(None); }
                neighbors.push(entry.id)?;
            }
        }
        neighbors.as_mut_slice().sort_unstable();
        require(!neighbors.as_slice().is_empty())?;
        for &right_id in neighbors.as_slice() {
            observe(cancel)?;
            let [u, v] = right.get(right_id)?.bounds;
            let mut hit = false;
            for &left_id in ids {
                observe(cancel)?;
                let [x, y] = left.get(left_id)?.bounds;
                hit |= !separated(x, u) && !separated(y, v);
            }
            require(hit)?;
        }
        for &id in ids {
            let [x, y] = left.get(id)?.bounds;
            for entry in self.window(x)? {
                observe(cancel)?;
                let [u, v] = right.get(entry.id)?.bounds;
                if !separated(x, u) && !separated(y, v) {
                    require(neighbors.as_slice().binary_search(&entry.id).is_ok())?;
                }
            }
        }
        Ok(Some(neighbors))
    }
}

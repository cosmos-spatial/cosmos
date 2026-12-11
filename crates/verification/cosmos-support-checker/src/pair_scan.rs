use crate::{
    check::{ExactNumbers, Numbers},
    error::{observe, overflow, rejected},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    FragmentBoundsSources, FragmentIntersectionComponent, FragmentIntersectionPoint, FragmentPairCapacity,
    PrimitiveFragment, QualifiedFragment, fragment_pair_intersection, qualified_fragment_pair_intersection,
    try_sort, SupportPredicates,
};
use core::cmp::Ordering::{Equal, Less};

pub(crate) fn index_count(n: usize) -> Result<usize> {
    if n == 0 {
        return Ok(0);
    }
    n.checked_next_power_of_two()
        .and_then(|leaves| leaves.checked_mul(2))
        .and_then(|tree| n.checked_mul(6).and_then(|count| count.checked_add(tree))
            .and_then(|count| count.checked_add(n.div_ceil(8))))
        .ok_or_else(overflow)
}

/// @brief 从完整输入域独立枚举闭盒交叠对并核对所有不同载体上的实际根。
/// @pre `original` 按原出现索引提供全部已核验精确片段，`pair_capacity` 与本批的独占布局同源。
/// @post 异载体实际共点连同对应原片段传给独立检查函数。
/// @complexity N 为原出现数、K 为闭盒交叠对数。筛选 O((N+K) log(N+1)) 次树动作，
/// O(N) 次精确盒界推导和 O(N log(N+1)) 次精确盒端比较。
/// 独占缓存有 N 条四来源记录，仅供本批使用，单对查询区只活一个查询。
pub(crate) fn visit_crossings<'a, 'n: 'a, 'd: 'a, 'w, 'c, N: PairNumbers<'w, 'c>>(
    n: usize,
    original: impl Fn(usize) -> Result<PairSource<'a, 'n, 'd>>,
    storage: PairStorage<'_>,
    pair_capacity: impl Fn(PrimitiveFragment<'a, 'n, 'd>, PrimitiveFragment<'a, 'n, 'd>) -> Result<FragmentPairCapacity>,
    numbers: &mut N,
    mut check: impl FnMut(
        &FragmentIntersectionPoint<'_, '_, 'a, 'n, 'd>,
        [PrimitiveFragment<'a, 'n, 'd>; 2],
        &mut N,
    ) -> Result<()>,
) -> Result<()> {
    let cancel = numbers.cancel();
    let PairStorage { indices, work, output } = storage;
    if indices.len() != index_count(n)? { return Err(overflow()); }
    if n == 0 {
        return Ok(());
    }
    let (bounds, indices) = indices.split_at_mut(n.div_ceil(8));
    for (block, slot) in bounds.iter_mut().enumerate() {
        let start = block * 8;
        let mut packed = 0u64;
        for i in 0..8.min(n - start) {
            observe(cancel)?;
            let source = original(start + i)?;
            packed |= u64::from(numbers.predicates().fragment_bound_sources(source.fragment())?.packed()) << (i * 8);
        }
        *slot = packed;
    }
    let boundary = |source: usize, axis, side| {
        let packed = (*bounds.get(source / 8).ok_or_else(rejected)? >> ((source % 8) * 8)) as u8;
        FragmentBoundsSources::packed_coordinate(packed, original(source)?.fragment(), axis, side)
    };
    let (events, rest) = indices.split_at_mut(2 * n);
    let (lows, rest) = rest.split_at_mut(n);
    let (highs, rest) = rest.split_at_mut(n);
    let (lo_rank, rest) = rest.split_at_mut(n);
    let (hi_rank, tree) = rest.split_at_mut(n);
    initialize(events, cancel)?;
    initialize(lows, cancel)?;
    initialize(highs, cancel)?;
    try_sort(events, |&a, &b| {
        observe(cancel)?;
        let (a, b) = (a as usize, b as usize);
        let l = boundary(a / 2, 0, a % 2)?;
        let r = boundary(b / 2, 0, b % 2)?;
        // 同一精确 X 先开启再关闭，因而共端、盒角及零 X 宽的闭投影均参与。
        Ok(numbers
            .predicates()
            .bound_scalars(l, r)?
            .then_with(|| (a % 2).cmp(&(b % 2))))
    })?;
    for (side, order) in [&mut *lows, &mut *highs].into_iter().enumerate() {
        try_sort(order, |&a, &b| {
            observe(cancel)?;
            let l = boundary(a as usize, 1, side)?;
            let r = boundary(b as usize, 1, side)?;
            numbers.predicates().bound_scalars(l, r)
        })?;
    }
    for (i, (&lo, &hi)) in lows.iter().zip(&*highs).enumerate() {
        observe(cancel)?;
        lo_rank[lo as usize] = i as u64;
        hi_rank[hi as usize] = (i + 1) as u64;
    }
    for slot in tree.iter_mut() {
        observe(cancel)?;
        *slot = 0;
    }
    for event in events.iter().copied() {
        observe(cancel)?;
        let (source, closing) = (event as usize / 2, event % 2 == 1);
        let rank = lo_rank[source] as usize;
        if closing {
            update(tree, rank, 0);
            continue;
        }
        let lo = boundary(source, 1, 0)?;
        let hi = boundary(source, 1, 1)?;
        let min_high = split(highs, |id| {
            observe(cancel)?;
            let high = boundary(id, 1, 1)?;
            Ok(numbers.predicates().scalars(high, lo)? == Less)
        })? + 1;
        let max_low = split(lows, |id| {
            observe(cancel)?;
            let low = boundary(id, 1, 0)?;
            Ok(numbers.predicates().scalars(low, hi)? != core::cmp::Ordering::Greater)
        })?;
        let fragment = original(source)?;
        visit(
            tree,
            [min_high as u64, max_low as u64],
            cancel,
            |leaf| {
                let active = original(lows[leaf] as usize)?;
                let primitives = [fragment.fragment(), active.fragment()];
                if numbers
                    .predicates()
                    .carriers(primitives[1].into(), primitives[0].into())?
                    == Equal
                {
                    return Ok(());
                }
                let cap = pair_capacity(primitives[0], primitives[1])?;
                let roots = match (fragment, active) {
                    (PairSource::Qualified(a), PairSource::Qualified(b)) => {
                        qualified_fragment_pair_intersection(a, b, work, output, &cap, cancel)?
                    }
                    _ => fragment_pair_intersection(primitives[0], primitives[1], work, output, &cap, cancel)?,
                };
                for i in 0..roots.len() {
                    let Some(FragmentIntersectionComponent::Point(point)) = roots.get(i) else {
                        return Err(rejected());
                    };
                    check(&point, primitives, numbers)?;
                }
                Ok(())
            },
        )?;
        update(tree, rank, hi_rank[source]);
    }
    Ok(())
}

/// 同一原始出现的实际数据。裸归并仍按其公开求交入口核验候选对。
#[derive(Clone, Copy)]
pub(crate) enum PairSource<'a, 'n, 'd> {
    Raw(PrimitiveFragment<'a, 'n, 'd>),
    Qualified(QualifiedFragment<'a, 'n, 'd>),
}

impl<'a, 'n, 'd> PairSource<'a, 'n, 'd> {
    fn fragment(self) -> PrimitiveFragment<'a, 'n, 'd> {
        match self {
            Self::Raw(value) => value,
            Self::Qualified(value) => value.fragment(),
        }
    }
}

/// 共用盒扫掠仅借精确谓词。冻结支撑端点回查还需保留自己的解码上下文。
pub(crate) trait PairNumbers<'w, 'c> {
    fn predicates(&mut self) -> &mut SupportPredicates<'w, 'c>;
    fn cancel(&self) -> CancellationToken<'c>;
}

impl<'w, 'c> PairNumbers<'w, 'c> for Numbers<'w, 'c> {
    fn predicates(&mut self) -> &mut SupportPredicates<'w, 'c> { &mut self.predicates }
    fn cancel(&self) -> CancellationToken<'c> { self.cancel }
}

impl<'w, 'c> PairNumbers<'w, 'c> for ExactNumbers<'w, 'c> {
    fn predicates(&mut self) -> &mut SupportPredicates<'w, 'c> { &mut self.predicates }
    fn cancel(&self) -> CancellationToken<'c> { self.cancel }
}

/// 独占索引、盒端来源及一对查询的幅值输出。每块实际容量由同次账目登记。
pub(crate) struct PairStorage<'w> {
    pub indices: &'w mut [u64],
    pub work: &'w mut [u32],
    pub output: &'w mut [u32],
}

fn initialize(order: &mut [u64], cancel: CancellationToken<'_>) -> Result<()> {
    for (i, item) in order.iter_mut().enumerate() {
        observe(cancel)?;
        *item = i as u64;
    }
    Ok(())
}

fn split(order: &[u64], mut before: impl FnMut(usize) -> Result<bool>) -> Result<usize> {
    let (mut lo, mut hi) = (0, order.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if before(order[mid] as usize)? {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

fn update(tree: &mut [u64], leaf: usize, value: u64) {
    let mut node = tree.len() / 2 + leaf;
    tree[node] = value;
    while node > 1 {
        node /= 2;
        tree[node] = tree[2 * node].max(tree[2 * node + 1]);
    }
}

/// 每个节点的值为其活动叶的最大纵向高秩；未活动为零。
/// 按子树横跨的低秩区间跳过不可能命中的节点，遍历只需固定控制状态。
fn visit(
    tree: &[u64],
    [minimum, low_end]: [u64; 2],
    cancel: CancellationToken<'_>,
    mut hit: impl FnMut(usize) -> Result<()>,
) -> Result<()> {
    let (mut node, mut begin, mut width) = (1usize, 0u64, (tree.len() / 2) as u64);
    loop {
        observe(cancel)?;
        if begin < low_end && tree[node] >= minimum {
            if width > 1 {
                width /= 2;
                node *= 2;
                continue;
            }
            hit(begin as usize)?;
        }
        begin += width;
        while node % 2 == 1 {
            if node == 1 {
                return Ok(());
            }
            width *= 2;
            node /= 2;
        }
        node += 1;
    }
}

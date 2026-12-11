use super::{Geometry, topology::EMPTY};
use crate::{
    error::{observe, overflow, rejected},
};
use cosmos_foundation::Result;
use cosmos_intersection::{PrimitiveFragment, try_sort};
use cosmos_numeric::{QuadraticBranch, RadicalRef};
use core::cmp::Ordering::{self, Equal, Greater, Less};

pub(super) fn tree_words(edges: usize) -> Result<usize> {
    if edges == 0 {
        return Ok(0);
    }
    edges
        .checked_next_power_of_two()
        .and_then(|nodes| nodes.checked_mul(8))
        .ok_or_else(overflow)
}

/// 每个临时盒界键引用已核顶点，或圆载体的准确纵向极值。不保存数值副本。
type Bounds = [u64; 4];

/// Checker 自建的静态闭盒树，叶按实际横向低端排列；内部盒取两个子盒的包络。
pub(super) struct Projection<'w> {
    edges: &'w [u64],
    nodes: &'w [u64],
}

impl<'w> Projection<'w> {
    /// 从同次检查的细分几何构造按闭盒 `(x 最低端, y 最低端)` 排序的树。
    /// `edges` 提供每边一个排列槽，`nodes` 由 `tree_words(edges.len())` 定长。
    /// 每边只求一次解析盒，盒界键引用借用期内不变的骨架；取消或比较失败直接返回。
    /// E 为细分边数，最坏使用 O(E log(E+1)) 次精确比较和现有的 O(E) 控制槽。
    pub(super) fn build(
        edges: &'w mut [u64],
        nodes: &'w mut [u64],
        geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    ) -> Result<Self> {
        let cancel = geom.numbers.cancel;
        let start = nodes.len() / 8;
        let (boxes, leaves) = nodes.split_at_mut(4 * start);
        // 前半区按边号暂存盒界，边数至多为 start。实叶搬运从前半区读、向后半区写。
        for (i, slot) in edges.iter_mut().enumerate() {
            observe(cancel)?;
            *slot = i as u64;
            set(boxes, i, edge_box(geom, i)?);
        }
        try_sort(edges, |&l, &r| {
            observe(cancel)?;
            let left = read(boxes, l as usize);
            let right = read(boxes, r as usize);
            let cmp = bound_ordering(geom, 0, left[0], right[0])?;
            if cmp == Equal {
                bound_ordering(geom, 1, left[2], right[2])
            } else {
                Ok(cmp)
            }
        })?;
        for (position, &edge) in edges.iter().enumerate() {
            observe(cancel)?;
            set(leaves, position, read(boxes, edge as usize));
        }
        for position in edges.len()..start {
            observe(cancel)?;
            set(leaves, position, [EMPTY; 4]);
        }
        // 子盒此时已是最终值，降序写父盒可覆盖暂存区；编号 0 不参与树查询。
        for node in (1..start).rev() {
            observe(cancel)?;
            let left = read(nodes, 2 * node);
            let right = read(nodes, 2 * node + 1);
            let mut both = left;
            if left[0] == EMPTY {
                both = right;
            } else if right[0] != EMPTY {
                for j in 0..4 {
                    let choose_left = if j % 2 == 0 { Less } else { Greater };
                    if ordering(geom, j / 2, left[j], right[j])? != choose_left {
                        both[j] = right[j];
                    }
                }
            }
            set(nodes, node, both);
        }
        Ok(Self { edges, nodes })
    }

    /// 报出所有与窗口闭盒相交的叶。访问量为实际未能保守排除的路径及其相邻节点。
    /// 栈开销固定，同一窗口不会重复报告边；边、角或单点接触均保留。
    pub(super) fn visit(
        &self,
        geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
        window: [[RadicalRef<'_, '_, '_>; 2]; 2],
        mut emit: impl FnMut(usize, &mut Geometry<'_, '_, '_, '_, '_, '_, '_>) -> Result<()>,
    ) -> Result<()> {
        if self.edges.is_empty() {
            return Ok(());
        }
        let start = self.nodes.len() / 8;
        let mut node = 1usize;
        loop {
            observe(geom.numbers.cancel)?;
            let bounds = read(self.nodes, node);
            if bounds[0] != EMPTY && overlaps(geom, bounds, window)? {
                if node < start {
                    node *= 2;
                    continue;
                }
                emit(self.edges[node - start] as usize, geom)?;
            }
            while node % 2 == 1 {
                if node == 1 {
                    return Ok(());
                }
                node /= 2;
            }
            node += 1;
        }
    }
}

fn overlaps(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    bounds: Bounds,
    window: [[RadicalRef<'_, '_, '_>; 2]; 2],
) -> Result<bool> {
    for (axis, [lo, hi]) in window.into_iter().enumerate() {
        if against(geom, axis, bounds[2 * axis], hi)? == Greater
            || against(geom, axis, bounds[2 * axis + 1], lo)? == Less
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn read(nodes: &[u64], node: usize) -> Bounds {
    core::array::from_fn(|i| nodes[4 * node + i])
}
fn set(nodes: &mut [u64], node: usize, bound: Bounds) {
    nodes[4 * node..4 * node + 4].copy_from_slice(&bound);
}

fn edge_box(geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>, edge: usize) -> Result<Bounds> {
    let row = geom.half(2 * edge)?;
    let [a, b] = row.endpoints;
    let [l, r] = order_ends(geom, a, b, 0)?;
    let [mut bottom, mut top] = order_ends(geom, a, b, 1)?;
    if let PrimitiveFragment::Arc { circle, .. } = geom.primitive(row.atom)? {
        // 已核子弧不跨左右极值。只有经过中心竖线时，纵投影才需纳入该半圆的极值。
        if geom.against(l as usize, 0, circle.h)? != Greater
            && geom.against(r as usize, 0, circle.h)? != Less
        {
            if l as usize == b {
                top = extreme_key(geom, row.atom, true);
            } else {
                bottom = extreme_key(geom, row.atom, false);
            }
        }
    }
    Ok([l, r, bottom, top])
}

fn order_ends(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    a: usize,
    b: usize,
    axis: usize,
) -> Result<[u64; 2]> {
    Ok(if geom.axis(a, b, axis)? == Greater {
        [b as u64, a as u64]
    } else {
        [a as u64, b as u64]
    })
}

pub(super) fn extreme_key(
    geom: &Geometry<'_, '_, '_, '_, '_, '_, '_>,
    atom: usize,
    upper: bool,
) -> u64 {
    geom.skeleton.vertex_count() as u64 + (atom as u64) * 2 + u64::from(upper)
}

fn ordering(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    axis: usize,
    left: u64,
    right: u64,
) -> Result<Ordering> {
    // 根式键直接借只读骨架，比较期间单独独占幅值区。
    let l = key_coordinate(geom.skeleton, axis, left)?;
    let r = key_coordinate(geom.skeleton, axis, right)?;
    geom.numbers.predicates.scalars(l, r)
}

/// 从独立核验过的骨架读取指定轴的盒界或坏高度键。
/// 整数闭包络仅裁决严格次序；精确相等由原谓词给出，全程独占本次的比较工作区。
pub(super) fn bound_ordering(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    axis: usize,
    left: u64,
    right: u64,
) -> Result<Ordering> {
    let l = key_coordinate(geom.skeleton, axis, left)?;
    let r = key_coordinate(geom.skeleton, axis, right)?;
    geom.numbers.predicates.bound_scalars(l, r)
}

pub(super) fn against(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    axis: usize,
    key: u64,
    value: RadicalRef<'_, '_, '_>,
) -> Result<Ordering> {
    let coordinate = key_coordinate(geom.skeleton, axis, key)?;
    geom.numbers.predicates.scalars(coordinate, value)
}

fn key_coordinate<'a>(
    skeleton: &'a super::Skeleton<'_, '_, '_, '_>,
    axis: usize,
    key: u64,
) -> Result<RadicalRef<'a, 'a, 'a>> {
    let original = skeleton.vertex_count() as u64;
    if key < original {
        return skeleton.point(key as usize).ok_or_else(rejected)?.radical(axis);
    }
    let local = key - original;
    let events = skeleton.rotation().events();
    let atom = events.edge((local / 2) as usize).ok_or_else(rejected)?;
    let Some(PrimitiveFragment::Arc { circle, .. }) = events.source_fragment(atom.carrier_source())
    else {
        return Err(rejected());
    };
    let branch = if local % 2 == 0 {
        QuadraticBranch::Negative
    } else {
        QuadraticBranch::Positive
    };
    RadicalRef::new([circle.h, circle.k][axis], branch, circle.radius_squared)
}

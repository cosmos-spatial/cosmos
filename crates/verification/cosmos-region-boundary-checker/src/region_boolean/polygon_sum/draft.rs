use super::{
    Vertex,
    blocks::{Blocks, cross, delta},
};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::polygon_sum::emit_convex_sum;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

pub(super) struct Draft<'l> {
    vertices: BudgetedScratch<'l, Vertex>,
    ends: BudgetedScratch<'l, usize>,
}

impl<'l> Draft<'l> {
    /// @brief 所有实际凸块对逐个生成闭环。底稿目录保持对的固定笛卡尔积次序。
    /// @complexity 边容量上界为 A 总边数×B 块数+B 总边数×A 块数；两项受检后申请。
    pub(super) fn build(
        blocks: &[Blocks<'_>; 2],
        ledger: &'l ResourceLedger,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let [a, edges_a] = blocks[0].size()?;
        let [b, edges_b] = blocks[1].size()?;
        let pairs = a.checked_mul(b).ok_or_else(capacity_error)?;
        let vertices = edges_a
            .checked_mul(b)
            .and_then(|n| n.checked_add(edges_b.checked_mul(a)?))
            .ok_or_else(capacity_error)?;
        let mut draft = Self {
            vertices: BudgetedScratch::try_allocate(ledger, vertices)?,
            ends: BudgetedScratch::try_allocate(ledger, pairs)?,
        };
        if pairs == 0 {
            return Ok(draft);
        }
        blocks[0].visit(cancel, |left| {
            blocks[1].visit(cancel, |right| {
                emit_convex_sum(left, right, cancel, |point| draft.vertices.push(point))?;
                draft.ends.push(draft.vertices.as_slice().len())
            })
        })?;
        Ok(draft)
    }

    pub(super) fn verify(
        self,
        blocks: &[Blocks<'_>; 2],
        cancel: CancellationToken<'_>,
    ) -> Result<CheckedDraft<'l>> {
        let vertices = self.vertices.as_slice();
        let ends = self.ends.as_slice();
        let pairs = blocks[0].size()?[0]
            .checked_mul(blocks[1].size()?[0])
            .ok_or_else(capacity_error)?;
        require(ends.len() == pairs)?;
        let mut start = 0;
        let mut actual = 0;
        if pairs != 0 {
            blocks[0].visit(cancel, |a| {
                blocks[1].visit(cancel, |b| {
                    observe(cancel)?;
                    let end = *ends.get(actual).ok_or_else(rejected)?;
                    verify_pair(a, b, vertices.get(start..end).ok_or_else(rejected)?, cancel)?;
                    actual += 1;
                    start = end;
                    Ok(())
                })
            })?;
        }
        require(actual == pairs && start == vertices.len())?;
        Ok(CheckedDraft(self))
    }
}

pub(super) struct CheckedDraft<'l>(Draft<'l>);

impl CheckedDraft<'_> {
    pub(super) fn rings(&self) -> (&[Vertex], &[usize]) {
        (self.0.vertices.as_slice(), self.0.ends.as_slice())
    }

    pub(super) fn single_convex_sum(&self) -> Option<CheckedConvexSum<'_>> {
        let (vertices, ends) = self.rings();
        (ends == [vertices.len()]).then_some(CheckedConvexSum(vertices))
    }
}

/// 唯一已核凸块对子和。只能从验证过完整块对、方向与平移锚点的实际底稿借出。
pub(crate) struct CheckedConvexSum<'a>(&'a [Vertex]);

impl CheckedConvexSum<'_> {
    pub(crate) fn vertices(&self) -> &[Vertex] {
        self.0
    }
}

/// @brief 从实际子和向量反证原边是否被完整、按方向耗尽，再核其平移锚点。
/// @note Producer 前向挑选最早方向。这里消费候选的实际方向，拒绝任何尚未出现的
/// 更早原边；同向边的位移必须完整相加。顶点平移不能只靠边形状签发。
fn verify_pair(
    a: &[Vertex],
    b: &[Vertex],
    ring: &[Vertex],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    require(ring.len() >= 3)?;
    let mut left = Source::from_low(a, cancel)?;
    let mut right = Source::from_low(b, cancel)?;
    require(ring[0] == sum(a[left.index], b[right.index]))?;
    let mut previous = None;
    for (i, &from) in ring.iter().enumerate() {
        observe(cancel)?;
        let vector = delta(from, ring[(i + 1) % ring.len()]);
        require(vector != [0, 0] && previous.is_none_or(|p| angular(p, vector) == Ordering::Less))?;
        let a = left.consume(vector)?;
        let b = right.consume(vector)?;
        require(vector == sum(a, b))?;
        previous = Some(vector);
    }
    require(left.pending == 0 && right.pending == 0)
}

struct Source<'a> {
    vertices: &'a [Vertex],
    index: usize,
    pending: usize,
}

impl<'a> Source<'a> {
    fn from_low(vertices: &'a [Vertex], cancel: CancellationToken<'_>) -> Result<Self> {
        let mut index = 0;
        for (i, &[x, y]) in vertices.iter().enumerate() {
            observe(cancel)?;
            if (y, x) < (vertices[index][1], vertices[index][0]) {
                index = i;
            }
        }
        Ok(Self {
            vertices,
            index,
            pending: vertices.len(),
        })
    }
    fn consume(&mut self, direction: Vertex) -> Result<Vertex> {
        if self.pending == 0 {
            return Ok([0, 0]);
        }
        let next = (self.index + 1) % self.vertices.len();
        let vector = delta(self.vertices[self.index], self.vertices[next]);
        match angular(vector, direction) {
            Ordering::Less => Err(rejected()),
            Ordering::Greater => Ok([0, 0]),
            Ordering::Equal => {
                self.index = next;
                self.pending -= 1;
                Ok(vector)
            }
        }
    }
}

fn angular(a: Vertex, b: Vertex) -> Ordering {
    let upper = |[x, y]: Vertex| y > 0 || (y == 0 && x > 0);
    upper(b).cmp(&upper(a)).then_with(|| 0.cmp(&cross(a, b)))
}

fn sum(a: Vertex, b: Vertex) -> Vertex {
    [a[0] + b[0], a[1] + b[1]]
}

#[cfg(test)]
mod tests;

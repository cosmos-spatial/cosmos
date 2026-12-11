
use crate::{
    PublishedSupport, SupportCarrier, error::{observe, require},
    published_input::{ProjectionEdge, PublishedGeometryProjection, with_projected_fragments},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, ContourClosure, ContourInput, PrimitiveFragment, QuadraticInputLimbs};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{ptr, slice};

/// 依操作数和各自规范边号建立精确借用。稳定点重借一次，边载体与边端号各读取一次。
pub(super) fn with_fragments<T>(
    inputs: &[&PublishedSupport],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    consume: impl FnOnce(&[PrimitiveFragment<'_, '_, '_>], [u64; 2]) -> Result<T>,
) -> Result<T> {
    with_projected_fragments(inputs, ledger, cancel, consume)
}

impl PublishedGeometryProjection for &PublishedSupport {
    fn point_count(&self) -> usize { PublishedSupport::point_count(self) }
    fn edge_count(&self) -> usize { PublishedSupport::edge_count(self) }

    fn point_limbs(&self, index: usize, cancel: CancellationToken<'_>) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        observe(cancel)?;
        Ok(self.payload().point(index)?.0.map(Into::into))
    }

    fn visit_edges<'a>(
        &'a self, cancel: CancellationToken<'_>, mut visit: impl FnMut(ProjectionEdge<'a>) -> Result<()>,
    ) -> Result<()> {
        let data = self.payload();
        for index in 0..self.edge_count() {
            observe(cancel)?;
            let edge = data.edge(index)?;
            let (terms, direction) = match edge.carrier {
                SupportCarrier::Line { a, b, c } => ([a, b, c], None),
                SupportCarrier::Circle { h, k, radius_squared } =>
                    ([h, k, radius_squared], Some(ArcDirection::Counterclockwise)),
            };
            visit(ProjectionEdge { coefficients: terms.map(Into::into), endpoints: edge.endpoints, direction })?;
        }
        Ok(())
    }
}

/// 每条片段各形成一个开放轮廓，描述槽计入同一次调用并在消费函数退出后归还。
pub(super) fn with_open_fragments<T>(
    fragments: &[PrimitiveFragment<'_, '_, '_>],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    consume: impl FnOnce(&[ContourInput<'_, '_, '_>]) -> Result<T>,
) -> Result<T> {
    let mut contours = BudgetedScratch::try_allocate(ledger, fragments.len())?;
    for fragment in fragments {
        observe(cancel)?;
        contours.push(ContourInput { fragments: slice::from_ref(fragment), closure: ContourClosure::Open })?;
    }
    // 空来源仍绑定当前构造作用域的锚，避免把另一空批次认作同一切片。
    let anchor = ContourInput { fragments: &fragments[..0], closure: ContourClosure::Open };
    let rows = if fragments.is_empty() { &slice::from_ref(&anchor)[..0] } else { contours.as_slice() };
    consume(rows)
}

/// 连续投影和开放轮廓均由同一封闭调用构造。两份输入按各自角色顺序解释，空侧不改变角色。
pub(super) fn with_bound_open_fragments<T, const N: usize>(
    inputs: [&PublishedSupport; N], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    consume: impl FnOnce(BoundSources<'_, '_, '_, '_, N>) -> Result<T>,
) -> Result<T> {
    with_fragments(&inputs, ledger, cancel, |full, bits| {
        with_open_fragments(full, ledger, cancel, |contours| {
            consume(BoundSources { inputs, contours, fragments: full, bits })
        })
    })
}

/// 绑定实际操作数的角色与同一不可变轮廓切片。等长替换及同几何重排均不是同一投影。
pub(super) struct BoundSources<'r, 's, 'a, 'n, const N: usize> {
    inputs: [&'r PublishedSupport; N],
    contours: &'s [ContourInput<'a, 'n, 'n>],
    fragments: &'s [PrimitiveFragment<'a, 'n, 'n>],
    bits: [u64; 2],
}

impl<'r, 's, 'a, 'n, const N: usize> BoundSources<'r, 's, 'a, 'n, N> {
    pub(super) fn contours(&self) -> &'s [ContourInput<'a, 'n, 'n>] { self.contours }
    pub(super) fn bits(&self) -> [u64; 2] { self.bits }
    pub(super) fn fragments(&self) -> &'s [PrimitiveFragment<'a, 'n, 'n>] { self.fragments }

    pub(super) fn verify(
        &self, inputs: [&PublishedSupport; N], actual: &[ContourInput<'_, '_, '_>], cancel: CancellationToken<'_>,
    ) -> Result<()> {
        observe(cancel)?;
        require(self.inputs.into_iter().zip(inputs).all(|(a, b)| ptr::eq(a, b))
            && ptr::eq(self.contours, actual))
    }
}

use crate::{ContourInput, PrimitiveFragment, overlap_preflight::{invalid, observe}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::QuadraticComparisonCapacity;

mod operations;

/// 绑定已经完整核验的原轮廓切片、展平数和载体/端点位长许可。
/// 只证明源资格。没有候选完整性或发布资格，也不保留工作区。
#[derive(Clone, Copy)]
pub struct QualifiedContours<'b, 'a, 'n, 'd> {
    contours: &'b [ContourInput<'a, 'n, 'd>],
    count: usize,
    limits: [u64; 2],
}

impl<'b, 'a, 'n, 'd> QualifiedContours<'b, 'a, 'n, 'd> {
    /// O(1) 借出形成资格的实际原轮廓。
    pub fn contours(&self) -> &'b [ContourInput<'a, 'n, 'd>] { self.contours }
    pub(crate) fn count(&self) -> usize { self.count }
    pub fn limits(&self) -> [u64; 2] { self.limits }

    /// 从同一原切片按轮廓和位置取得片段资格，越界返回 `None`。
    pub fn fragment(&self, contour: usize, position: usize) -> Option<QualifiedFragment<'a, 'n, 'd>> {
        let fragment = *self.contours.get(contour)?.fragments.get(position)?;
        Some(QualifiedFragment { fragment, limits: self.limits })
    }
}

/// 受检非零闭片段和覆盖它的位长许可。原借用活跃期间支撑及端点不可改写。
#[derive(Clone, Copy)]
pub struct QualifiedFragment<'a, 'n, 'd> {
    fragment: PrimitiveFragment<'a, 'n, 'd>,
    limits: [u64; 2],
}

impl<'a, 'n, 'd> QualifiedFragment<'a, 'n, 'd> {
    pub fn fragment(&self) -> PrimitiveFragment<'a, 'n, 'd> { self.fragment }
    pub(crate) fn allows(&self, [h, e]: [u64; 2]) -> bool {
        self.limits[0] <= h && self.limits[1] <= e
    }

    /// 单片资格工厂。完整构造仍检查载体、端点、位长和退化。O(L³)，只借原片。
    pub(crate) fn check(
        fragment: PrimitiveFragment<'a, 'n, 'd>, limits: [u64; 2], workspace: &mut [u32],
        comparison: &QuadraticComparisonCapacity, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        crate::pair_query::validate_fragment(fragment, limits[0], limits[1], workspace, comparison, cancel)?;
        Ok(Self { fragment, limits })
    }
}

/// 仅由已受控的完整轮廓遍历签发。回调可派生盒界，并只看到当下已检原片。
/// 成功要求全部非空轮廓、相邻连接、显式闭合末首和展平总数通过检查。
pub(crate) fn check_contours<'b, 'a, 'n, 'd>(
    contours: &'b [ContourInput<'a, 'n, 'd>], count: usize, limits: [u64; 2],
    geometry: &mut crate::fragment_candidates::bounds::Geometry<'_, '_>,
    mut visit: impl FnMut(usize, usize, usize, QualifiedFragment<'a, 'n, 'd>, &mut crate::fragment_candidates::bounds::Geometry<'_, '_>) -> Result<()>,
) -> Result<QualifiedContours<'b, 'a, 'n, 'd>> {
    let mut next = 0usize;
    for (contour, row) in contours.iter().enumerate() {
        observe(geometry.cancel)?;
        if row.fragments.len() > count - next { return Err(invalid()); }
        geometry.visit_contour(row, limits, |position, fragment, geometry| {
            visit(next, contour, position, fragment, geometry)?;
            next += 1;
            Ok(())
        })?;
    }
    if next != count { return Err(invalid()); }
    observe(geometry.cancel)?;
    Ok(QualifiedContours { contours, count, limits })
}

pub(crate) struct QualifiedFragmentSlice<'b, 'a, 'n, 'd> {
    fragments: &'b [PrimitiveFragment<'a, 'n, 'd>],
    limits: [u64; 2],
}

impl<'a, 'n, 'd> QualifiedFragmentSlice<'_, 'a, 'n, 'd> {
    pub(crate) fn fragment(&self, index: usize) -> Option<QualifiedFragment<'a, 'n, 'd>> {
        let fragment = *self.fragments.get(index)?;
        Some(QualifiedFragment { fragment, limits: self.limits })
    }
}

/// 先逐个核对真实片段，直到整批资格成立才返回可按索引借出的视图。
pub(crate) fn check_flat_fragments<'b, 'a, 'n, 'd>(
    fragments: &'b [PrimitiveFragment<'a, 'n, 'd>], limits: [u64; 2],
    geometry: &mut crate::fragment_candidates::bounds::Geometry<'_, '_>,
    mut read: impl FnMut(usize, PrimitiveFragment<'a, 'n, 'd>, &mut crate::fragment_candidates::bounds::Geometry<'_, '_>) -> Result<()>,
) -> Result<QualifiedFragmentSlice<'b, 'a, 'n, 'd>> {
    for (index, &fragment) in fragments.iter().enumerate() {
        let checked = QualifiedFragment::check(fragment, limits, geometry.workspace, geometry.capacity, geometry.cancel)?;
        read(index, checked.fragment(), geometry)?;
    }
    observe(geometry.cancel)?;
    Ok(QualifiedFragmentSlice { fragments, limits })
}

use crate::{CancellationToken, Region, Result};
use cosmos_region_boundary_checker::transform_published_region;
use core::mem::size_of;

pub use cosmos_region_boundary_checker::{RegionSimilarity, RegionSimilarityCost, SimilarityOrientation};
pub use cosmos_intersection::RationalInputLimbs as SimilarityRational;

impl Region {
    /// 对已发布的线弧区域施加精确有理相似变换，返回新的自持规范区域。
    pub fn transform(&self, transform: RegionSimilarity<'_>) -> Result<Self> {
        self.transform_with_cancel(transform, CancellationToken::empty())
    }

    /// 可取消的精确相似变换。平移分量以纳米表示，线性分量无量纲。
    /// 输入点及边可含二次端点，允许孔、共点、多个材料分量及空区域。反射后沿材料在左
    /// 重定向，整圆在目标坐标选择规范锚点。实际结果超出 P0 整纳米输入域时仍保留精确值。
    /// 结果可以继续用于普通 Region 运算，后继按新结果的实际表示和资源重新准入。
    /// 检验参数、构造、独立核验和冻结提交共用本次工作集。错误和取消均无部分结果。
    pub fn transform_with_cancel(
        &self, transform: RegionSimilarity<'_>, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        self.transform_with_cost(transform, cancel).map(|(region, _)| region)
    }

    /// 执行相同的变换并带回实际受控账目。成本不包括原区域构造与调用方读取结果。
    pub fn transform_with_cost(
        &self, transform: RegionSimilarity<'_>, cancel: CancellationToken<'_>,
    ) -> Result<(Self, RegionSimilarityCost)> {
        let outer = size_of::<(
            [&Self; 3], [RegionSimilarity<'_>; 3], [CancellationToken<'_>; 3],
            [Result<(Self, RegionSimilarityCost)>; 3],
        )>() as u64;
        let (region, cost) = transform_published_region(&self.0, transform, cancel, outer)?;
        Ok((Self(region), cost))
    }
}

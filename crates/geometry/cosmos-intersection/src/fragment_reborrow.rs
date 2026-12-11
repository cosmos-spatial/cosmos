//! 保留全部精确幅值的两层闭片段再输入。
use crate::{
    ArcDirection, PointInput, PrimitiveFragment, QuadraticInputLimbs, RationalCircleInput,
    RationalInputLimbs, RationalLineInput, check_quadratic_input, check_rational_input,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{NaturalCapacity, QuadraticBranch, QuadraticRef, RationalRef};

/// 闭片段的完整幅值输入。直线的系数为 [a, b, c]，圆为 [h, k, radius_squared]。
/// 两端点各按 [x, y] 排列。无弧向表示线段，有弧向表示按该方向解释的解析闭弧。
/// 该视图仅传递描述，求交入口负责载体、二次域、端点关联及退化核验。
pub struct FragmentInputLimbs<'a> {
    pub coefficients: [RationalInputLimbs<'a>; 3],
    pub endpoints: [[QuadraticInputLimbs<'a>; 2]; 2],
    pub arc_direction: Option<ArcDirection>,
}

impl<'a> FragmentInputLimbs<'a> {
    /// 本片载体和端点全部有理分量的最大位长。只读取同一不可变描述，不再做几何检查。
    pub fn maximum_component_bits(&self, cancel: CancellationToken<'_>) -> Result<u64> {
        let plan = self.plan(cancel)?;
        Ok(plan.h.max(plan.e))
    }

    /// 规划有理检查与二次检查顺序共用的独占初始化工作区。实际位长读取为 O(1)。
    pub fn reborrow_workspace_layout(&self, cancel: CancellationToken<'_>) -> Result<BufferLayout<u32>> {
        Ok(self.plan(cancel)?.layout)
    }

    /// 重借全部有理分量。短工作区在写入前返回 `InternalInvariantViolation`，
    /// 取消、非规范幅值和数值错误沿受检入口返回。
    /// 输出只借现有幅值。K 为两类分量最大位长，耗时 O(K³)，暂存 O(K) 位。
    pub fn reborrow(&self, workspace: &mut [u32], cancel: CancellationToken<'_>) -> Result<ReborrowedFragment<'a>> {
        let plan = self.plan(cancel)?;
        let workspace_words = plan.layout.capacity();
        if workspace.len() < workspace_words {
            return Err(invalid());
        }
        let mut rational = |value| check_rational_input(value, workspace, &plan.natural, &plan.scratch, cancel);
        let mut coordinate = |value: QuadraticInputLimbs<'a>| -> Result<_> {
            let center = rational(value.center)?;
            let radical = value.radical.map(|(branch, b)| Ok((branch, rational(b)?))).transpose()?;
            Ok(Coordinate { center, radical })
        };
        let [[ax, ay], [bx, by]] = self.endpoints;
        let endpoints = [[coordinate(ax)?, coordinate(ay)?], [coordinate(bx)?, coordinate(by)?]];
        let [a, b, c] = self.coefficients;
        let coefficients = [rational(a)?, rational(b)?, rational(c)?];
        Ok(ReborrowedFragment {
            coefficients,
            endpoints,
            arc_direction: self.arc_direction,
            component_bits: (plan.h, plan.e),
            workspace_words,
        })
    }

    fn plan(&self, cancel: CancellationToken<'_>) -> Result<ReborrowPlan> {
        observe(cancel)?;
        let mut h = 1;
        for term in self.coefficients {
            h = h.max(term.component_bits(cancel)?);
        }
        let mut e = 1;
        for coordinate in self.endpoints.into_iter().flatten() {
            e = e.max(coordinate.center.component_bits(cancel)?);
            if let Some((_, b)) = coordinate.radical {
                e = e.max(b.component_bits(cancel)?);
            }
        }
        let k = h.max(e);
        let natural = NaturalCapacity::for_max_bits(k)?;
        let scratch = NaturalCapacity::for_max_bits(k.checked_add(1).ok_or_else(overflow)?)?;
        // 平方根最大槽的位宽为 ceil(K/2)+2。K=1 时三位仍装入一个字，其余不超过 K+1。
        let words = scratch.limb_capacity().checked_mul(4).ok_or_else(overflow)?;
        let layout = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
        Ok(ReborrowPlan { h, e, natural, scratch, layout })
    }
}

struct ReborrowPlan {
    h: u64,
    e: u64,
    natural: NaturalCapacity,
    scratch: NaturalCapacity,
    layout: BufferLayout<u32>,
}

/// 完成有理检查的闭片段描述符，持有定长控制对象并借原幅值。
pub struct ReborrowedFragment<'n> {
    coefficients: [RationalRef<'n, 'n>; 3],
    endpoints: [[Coordinate<'n>; 2]; 2],
    arc_direction: Option<ArcDirection>,
    component_bits: (u64, u64),
    workspace_words: usize,
}

struct Coordinate<'n> {
    center: RationalRef<'n, 'n>,
    radical: Option<(QuadraticBranch, RationalRef<'n, 'n>)>,
}

impl<'n> ReborrowedFragment<'n> {
    /// 直接读取同一已检片段的三个规范载体系数，供只用载体的截线计算共享。
    pub fn coefficients(&self) -> &[RationalRef<'n, 'n>; 3] { &self.coefficients }

    /// 保留截线所需的载体借用，结束对端点重借描述的持有。O(1)，无幅值复制。
    pub fn into_coefficients(self) -> [RationalRef<'n, 'n>; 3] { self.coefficients }

    /// 返回载体系数 H 和端点分量 E 的准确最大位长，供单对容量独立使用。
    pub fn component_bits(&self) -> (u64, u64) {
        self.component_bits
    }

    /// 核验并借出端点二次值。使用与有理重借同一布局，工作区须独占并与输入分离。
    /// 成功视图借自身描述符和原幅值，允许立刻复用工作区。失败不交付片段。
    /// K 为端点最大分量位长，耗时 O(K²)，暂存按重借布局预备。
    pub fn view<'a>(&'a self, workspace: &mut [u32], cancel: CancellationToken<'_>) -> Result<ReborrowedFragmentView<'a, 'n>> {
        observe(cancel)?;
        if workspace.len() < self.workspace_words {
            return Err(invalid());
        }
        let mut coordinate = |value: &'a Coordinate<'n>| {
            let radical = value.radical.as_ref().map(|(branch, b)| (*branch, b));
            check_quadratic_input(&value.center, radical, workspace, cancel)
        };
        let [[ax, ay], [bx, by]] = &self.endpoints;
        let endpoints = [[coordinate(ax)?, coordinate(ay)?], [coordinate(bx)?, coordinate(by)?]];
        Ok(ReborrowedFragmentView { coefficients: &self.coefficients, endpoints, arc_direction: self.arc_direction })
    }
}

/// 二次视图保存 `PointInput` 所借的控制对象，始终绑定原闭片段描述符。
pub struct ReborrowedFragmentView<'a, 'n> {
    coefficients: &'a [RationalRef<'n, 'n>; 3],
    endpoints: [[QuadraticRef<'a, 'n, 'n>; 2]; 2],
    arc_direction: Option<ArcDirection>,
}

impl<'n> ReborrowedFragmentView<'_, 'n> {
    /// 直接作为现有闭片段查询输入。O(1)，同载体结果的端点可能保留本视图的借用。
    pub fn fragment(&self) -> PrimitiveFragment<'_, 'n, 'n> {
        let [a, b, c] = self.coefficients;
        let endpoints = self.endpoints.each_ref().map(|[x, y]| PointInput { x, y });
        match self.arc_direction {
            Some(direction) => PrimitiveFragment::Arc {
                circle: RationalCircleInput { h: a, k: b, radius_squared: c }, endpoints, direction,
            },
            None => PrimitiveFragment::Segment { line: RationalLineInput { a, b, c }, endpoints },
        }
    }
}

fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

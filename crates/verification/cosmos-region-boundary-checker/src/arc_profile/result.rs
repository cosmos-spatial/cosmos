use super::entry;
use crate::error::{rejected, require};
use core::cmp::Ordering;
use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};
use cosmos_region_boundary::arc_profile::{CircularSource, OCCURRENCES, Query, Root};
use cosmos_support_checker::DirectedFragment;
use cosmos_region_boundary::ClearanceSupport;

pub(crate) const MAX_KNOTS: usize = 1 + 4 * (OCCURRENCES - 1);

/// 有向弧的精确行程位置。先按图号、再按图内 t 排序，接缝取前图末端。
/// 位置解释依赖原始源弧。t 是相对本图起点的半角正切，不是弧长比例。
#[derive(Clone, Copy, Debug)]
pub struct ArcClearanceParameter {
    pub(crate) chart: u8,
    pub(crate) root: Root,
}

/// 图内 t 满足 (a+h√r)t²+2bt+c+h√r=0。√r 取正实根。
/// 二次式按实根大小取 −1 或 1，重根两支同值。一次式分支为 0。
#[derive(Clone, Copy, Debug)]
pub struct ArcParameterParts {
    pub a: i128,
    pub b: i128,
    pub c: i128,
    pub h: i128,
    pub r: i128,
    pub branch: i8,
}

impl ArcClearanceParameter {
    /// 以图号 0～3 和图内半角正切 t∈[0,1] 指定坐标。分母须为正。
    /// 后图 t=0 统一为前图 t=1。实际源弧可能较短，定位时仍核对真实行程域。
    pub fn from_chart_ratio(chart: u8, numerator: u64, denominator: u64) -> Result<Self> {
        if chart >= 4 || denominator == 0 || numerator > denominator {
            return Err(Error {
                code: ErrorCode::ContractMismatch,
                stage: Some(ErrorStage::InputValidation), input_index: None,
            });
        }
        if chart > 0 && numerator == 0 {
            return Ok(Self { chart: chart - 1, root: Root::ratio(1, 1) });
        }
        Ok(Self { chart, root: Root::ratio(numerator, denominator) })
    }

    pub fn chart_index(self) -> u8 { self.chart }

    /// 精确系数的副本。不同表达式可以对应同一位置。
    pub fn parts(self) -> ArcParameterParts {
        let f = self.root.form;
        ArcParameterParts { a: f.a, b: f.b, c: f.c, h: f.h, r: f.r, branch: self.root.branch }
    }

    /// 按图号与图内参数比较，不核对来源。仅同一有向源弧上可解释为行程次序。
    /// 同图时使用一次受控申请。失败返回原错误。
    pub fn compare(self, other: Self) -> Result<Ordering> {
        match self.chart.cmp(&other.chart) {
            Ordering::Equal => entry::compare(self.root, other.root),
            order => Ok(order),
        }
    }

    /// 将本图内的 t 与非负比值比较，允许未约分及大于 1 的比值。
    /// 分母为零返回输入错误，资源失败不推断次序。
    pub fn compare_ratio(self, numerator: u64, denominator: u64) -> Result<Ordering> {
        if denominator == 0 {
            return Err(Error {
                code: ErrorCode::ContractMismatch,
                stage: Some(ErrorStage::InputValidation), input_index: None,
            });
        }
        entry::compare(self.root, Root::ratio(numerator, denominator))
    }
}

/// 行程中的一个点及其后开区间。比较的左侧为点到目标的真实距离。
#[derive(Clone, Copy, Debug)]
pub struct ArcClearanceKnot {
    parameter: ArcClearanceParameter,
    at: Ordering,
    after: Option<Ordering>,
}

impl ArcClearanceKnot {
    pub fn parameter(self) -> ArcClearanceParameter { self.parameter }
    pub fn at(self) -> Ordering { self.at }
    pub fn after(self) -> Option<Ordering> { self.after }
}

/// 从原起点到原终点的三态净距分段。按值保存，无借用、无共享写入。
pub struct Profile<S, T> {
    source: S,
    target: T,
    threshold: u32,
    knots: [ArcClearanceKnot; MAX_KNOTS],
    len: usize,
}

pub(crate) type CheckedArcProfile = Profile<CircularSource, ClearanceSupport>;

/// 片段单对的固定结果类型。独立引用方法项时也无需推断目标类型。
pub type ArcClearanceProfile = Profile<DirectedFragment, DirectedFragment>;

impl<S: Copy, T: Copy> Profile<S, T> {
    pub fn source(&self) -> S { self.source }
    pub fn target(&self) -> T { self.target }
    pub fn threshold_nm(&self) -> u32 { self.threshold }
    pub fn knots(&self) -> &[ArcClearanceKnot] { &self.knots[..self.len] }
}

impl CheckedArcProfile {
    /// 只有原输入确为片段，才能转交给旧单对接口。保留同一份已核验的切点。
    pub(super) fn into_fragment(self) -> Result<ArcClearanceProfile> {
        let CircularSource::Arc(source) = self.source else { return Err(rejected()); };
        let ClearanceSupport::Fragment(target) = self.target else { return Err(rejected()); };
        Ok(ArcClearanceProfile {
            source, target, threshold: self.threshold, knots: self.knots, len: self.len,
        })
    }

    /// 闭合行程只核对同一目标在首末点的值。左右开区间不必相同。
    pub(super) fn verify_return(&self) -> Result<()> {
        if matches!(self.source, CircularSource::Traversal(_)) {
            require(self.len >= 2)?;
            let (a, b) = (self.knots[0], self.knots[self.len - 1]);
            require(a.parameter.chart == 0 && a.parameter.root == Root::ratio(0, 1))?;
            require(b.parameter.chart == 3 && b.parameter.root == Root::ratio(1, 1))?;
            require(a.at == b.at && a.after.is_some() && b.after.is_none())?;
        }
        Ok(())
    }

    pub(super) fn empty(query: Query) -> Self {
        let unused = ArcClearanceKnot {
            parameter: ArcClearanceParameter { chart: 0, root: Root::ratio(0, 1) },
            at: Ordering::Equal, after: None,
        };
        Self {
            source: query.source(), target: query.target(), threshold: query.threshold(),
            knots: [unused; MAX_KNOTS], len: 0,
        }
    }

    /// 图尾暂存待补的右侧。下一图核对同一点后才能决定是否消去该接缝。
    pub(super) fn record(
        &mut self, chart: u8, root: Root, at: Ordering, after: Option<Ordering>, seam: bool,
    ) -> Result<()> {
        if seam {
            require(self.len >= 2 && after.is_some())?;
            let end = &mut self.knots[self.len - 1];
            require(end.after.is_none() && end.at == at)?;
            end.after = after;
            if after == Some(at) && self.knots[self.len - 2].after == Some(at) {
                self.len -= 1;
            }
        } else {
            if self.len > 0 && after == Some(at) && self.knots[self.len - 1].after == Some(at) {
                return Ok(());
            }
            *self.knots.get_mut(self.len).ok_or_else(rejected)? = ArcClearanceKnot {
                parameter: ArcClearanceParameter { chart, root }, at, after,
            };
            self.len += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::{CancellationToken, ErrorCode};
    use cosmos_intersection::ArcDirection;
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_region_boundary::arc_profile::{CircleTraversal, build_chart};
    use cosmos_runtime::ResourceLedger;
    use crate::region_boolean::WORKING_SET_LIMIT;

    #[test]
    fn reject_swapped_return_values_even_with_identical_global_counts() {
        let center = Point::default();
        let start = Point::try_from_i32(RawPoint32::new(3, 4)).unwrap();
        let path = CircleTraversal { center, start, direction: ArcDirection::Clockwise };
        let source = CircularSource::Traversal(path);
        let query = |p| Query::on_path(source, ClearanceSupport::Point(p), 0).unwrap();
        let cancel = CancellationToken::empty();
        let fixed = entry::controls(0).unwrap();
        let ledger = ResourceLedger::new(0, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        entry::with_workspace(&ledger, cancel, |work| {
            let mut a = entry::checked_profile(query(start), work, cancel)?;
            let mut b = entry::checked_profile(query(center), work, cancel)?;
            assert_eq!((a.len, b.len), (2, 2));
            core::mem::swap(&mut a.knots[1].at, &mut b.knots[1].at);
            assert_eq!(a.verify_return().unwrap_err().code, ErrorCode::CandidateRejected);
            assert_eq!(b.verify_return().unwrap_err().code, ErrorCode::CandidateRejected);

            let q = query(center);
            let mut c = build_chart(q, 2, work)?;
            let reject = |value: &cosmos_region_boundary::arc_profile::Candidate| {
                assert_eq!(super::super::constraints::verify(q, 2, value).unwrap_err().code,
                    ErrorCode::CandidateRejected);
            };
            c.chart.last = true;
            reject(&c);
            c.chart.last = false;
            c.chart.w.swap(0, 1);
            reject(&c);
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }
}

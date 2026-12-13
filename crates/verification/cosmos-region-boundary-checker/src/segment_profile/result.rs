use super::entry;
use crate::error::rejected;
use core::cmp::Ordering;
use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::{MAX_EVENTS, Parameter, Query};
use cosmos_support_checker::DirectedFragment;
use cosmos_region_boundary::ClearanceSupport;

/// 源段上的无量纲参数。可独立于查询结果保存，使用实值比较判断相等。
#[derive(Clone, Copy, Debug)]
pub struct ClearanceParameter(pub(super) Parameter);

/// 参数 t=(offset + branch·√(constant + coefficient·√radicand)) / denominator。
/// 两层根取非负实根，branch 为 −1、0 或 1，分母严格为正。表达式无唯一编码要求。
#[derive(Clone, Copy, Debug)]
pub struct ClearanceParameterParts {
    pub offset: i128,
    pub branch: i8,
    pub constant: i128,
    pub coefficient: i128,
    pub radicand: i128,
    pub denominator: i128,
}

impl ClearanceParameter {
    /// 构造闭域 [0,1] 内的直段行程参数。保留所给分数，分母必须为正。
    pub fn from_ratio(numerator: u32, denominator: u32) -> Result<Self> {
        if denominator == 0 || numerator > denominator {
            return Err(Error {
                code: ErrorCode::ContractMismatch,
                stage: Some(ErrorStage::InputValidation), input_index: None,
            });
        }
        Ok(Self(Parameter::ratio(numerator.into(), denominator.into())))
    }

    /// 取得精确整数系数的副本。修改副本不会改变已发布的参数。
    pub fn parts(self) -> ClearanceParameterParts {
        let p = self.0;
        ClearanceParameterParts {
            offset: p.n, branch: p.branch, constant: p.square.u, coefficient: p.square.v,
            radicand: p.square.r, denominator: p.d,
        }
    }

    /// 精确比较两个参数值，允许来自不同查询。没有来源身份比较的含义。
    /// 两个底根至多需要一次定容临时申请，资源失败按原错误返回。
    pub fn compare(self, other: Self) -> Result<Ordering> {
        entry::compare(self.0, other.0)
    }

    /// 比较 t 与非负有理数 numerator/denominator，允许非最简分数及大于 1 的数。
    /// 分母为零返回输入合同错误，资源失败不解释为相等。
    pub fn compare_ratio(self, numerator: u32, denominator: u32) -> Result<Ordering> {
        if denominator == 0 {
            return Err(Error {
                code: ErrorCode::ContractMismatch,
                stage: Some(ErrorStage::InputValidation), input_index: None,
            });
        }
        entry::compare(self.0, Parameter::ratio(numerator.into(), denominator.into()))
    }
}

/// 一个闭点及其后开区间的净距比较。末点没有后继区间。
#[derive(Clone, Copy, Debug)]
pub struct ClearanceKnot {
    parameter: ClearanceParameter,
    at: Ordering,
    after: Option<Ordering>,
}

impl ClearanceKnot {
    pub fn parameter(self) -> ClearanceParameter { self.parameter }
    /// 当前点的真实距离与阈值的比较。
    pub fn at(self) -> Ordering { self.at }
    /// 当前点到下一点之间，整个开区间的比较。
    pub fn after(self) -> Option<Ordering> { self.after }
}

/// 从 t=0 到 t=1 的完整三态分段，连同本次原始输入一起按值保存。
/// 输出与调用暂存无关，读取不分配、无共享写，可并发只读。
pub struct Profile<T> {
    source: [Point; 2],
    target: T,
    threshold: u32,
    knots: [ClearanceKnot; MAX_EVENTS],
    len: usize,
}

pub(crate) type CheckedProfile = Profile<ClearanceSupport>;

/// 片段单对的固定结果类型。独立引用方法项时也无需推断目标类型。
pub type ClearanceProfile = Profile<DirectedFragment>;

impl<T: Copy> Profile<T> {
    pub fn source(&self) -> [Point; 2] { self.source }
    pub fn target(&self) -> T { self.target }
    pub fn threshold_nm(&self) -> u32 { self.threshold }

    /// 严格升序的切点，首末参数恒为 0 和 1。即使路径静止也保留参数域。
    pub fn knots(&self) -> &[ClearanceKnot] { &self.knots[..self.len] }
}

impl CheckedProfile {
    /// 只有原输入确为片段，才能转交给旧单对接口。保留同一份已核验的切点。
    pub(super) fn into_fragment(self) -> Result<ClearanceProfile> {
        let ClearanceSupport::Fragment(target) = self.target else { return Err(rejected()); };
        Ok(ClearanceProfile {
            source: self.source, target, threshold: self.threshold, knots: self.knots, len: self.len,
        })
    }

    pub(super) fn empty(query: Query) -> Self {
        let unused = ClearanceKnot {
            parameter: ClearanceParameter(Parameter::ratio(0, 1)),
            at: Ordering::Equal, after: None,
        };
        Self {
            source: query.path(), target: query.target(), threshold: query.threshold(),
            knots: [unused; MAX_EVENTS], len: 0,
        }
    }

    pub(super) fn push(&mut self, t: Parameter, at: Ordering, after: Option<Ordering>) -> Result<()> {
        let slot = self.knots.get_mut(self.len).ok_or_else(rejected)?;
        *slot = ClearanceKnot { parameter: ClearanceParameter(t), at, after };
        self.len += 1;
        Ok(())
    }
}

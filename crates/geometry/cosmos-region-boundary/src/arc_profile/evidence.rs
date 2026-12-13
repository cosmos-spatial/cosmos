use super::CircularSource;
use crate::ClearanceSupport;
use cosmos_pointset::Point;
use cosmos_intersection::ArcDirection;
use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};
use cosmos_support_checker::{DirectedFragment, validate_directed_fragment};

pub const OCCURRENCES: usize = 14;

/// 即使批量查询没有目标，源仍须为可独立解释的有向圆弧。
pub fn validate_source(source: DirectedFragment) -> Result<()> {
    validate_directed_fragment(source)?;
    if !matches!(source, DirectedFragment::Arc { .. }) {
        return Err(Error {
            code: ErrorCode::ContractMismatch,
            stage: Some(ErrorStage::InputValidation), input_index: None,
        });
    }
    Ok(())
}

/// 从 start 沿指定方向恰走一整周。起点与终点同位，属于两个独立的行程位置。
/// center 与 start 必须是两个相异的 P0 点。圆周其余位置允许在输入窗口外。
#[derive(Clone, Copy)]
pub struct CircleTraversal {
    pub center: Point,
    pub start: Point,
    pub direction: ArcDirection,
}

/// 经整纳米输入校验的查询，外部不能变更字段或绕过校验。
#[derive(Clone, Copy)]
pub struct Query {
    source: CircularSource,
    target: ClearanceSupport,
    threshold: u32,
}

impl Query {
    pub fn new(source: DirectedFragment, target: DirectedFragment, threshold: u32) -> Result<Self> {
        Self::from_support(source, ClearanceSupport::Fragment(target), threshold)
    }

    pub fn from_support(source: DirectedFragment, target: ClearanceSupport, threshold: u32) -> Result<Self> {
        Self::on_path(CircularSource::Arc(source), target, threshold)
    }

    pub fn on_path(source: CircularSource, target: ClearanceSupport, threshold: u32) -> Result<Self> {
        source.validate()?;
        target.validate()?;
        Ok(Self { source, target, threshold })
    }

    pub fn source(self) -> CircularSource { self.source }
    pub fn target(self) -> ClearanceSupport { self.target }
    pub fn threshold(self) -> u32 { self.threshold }
}

/// F(t)=(a+h√r)t²+2bt+c+h√r。r 正，h 可为零。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    pub a: i128,
    pub b: i128,
    pub c: i128,
    pub h: i128,
    pub r: i128,
}

/// 分支按实值从小到大为 −1、1。一次方程用 0。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Root {
    pub form: Form,
    pub branch: i8,
}

impl Root {
    pub const fn ratio(n: u64, d: u64) -> Self {
        Self {
            form: Form { a: 0, b: d as i128, c: -2 * n as i128, h: 0, r: 1 },
            branch: 0,
        }
    }
}

/// 起始径向量、正向四分之一周的径向量、尾参数及是否到达原终点。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Chart {
    pub u: [i128; 2],
    pub w: [i128; 2],
    pub limit: Root,
    pub last: bool,
}

/// 每图先按两端、两门、上下界存证。0、1 为图端，第 i 项的出现编号为 2+2i、3+2i。
pub struct Candidate {
    pub chart: Chart,
    pub forms: [Form; 6],
    pub union: bool,
    pub order: [u8; OCCURRENCES],
    pub len: usize,
}

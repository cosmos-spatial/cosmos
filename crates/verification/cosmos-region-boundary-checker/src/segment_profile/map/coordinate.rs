//! 在精确行程参数处判定半纳米界和有向直线两侧。
//! 直段化为一次根比较，圆行程清除正分母后至多比较两个实根。

use super::point_source::PointSource;
use crate::arc_profile::expected_chart;
use crate::error::{cancel_at, observe_at, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::{arc_profile::{self as arc, Form, Root}, segment_profile as line};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) type Compare<'a> = dyn FnMut(usize, i128) -> Result<Ordering> + 'a;

pub(super) type Projection<'a> = dyn FnMut([i32; 2], [i64; 2]) -> Result<Ordering> + 'a;
type Linear<'a> = dyn FnMut([i128; 2], i128) -> Result<Ordering> + 'a;

fn dot(a: [i128; 2], b: [i128; 2]) -> i128 { a[0] * b[0] + a[1] * b[1] }

impl PointSource {
    /// @brief 在同一受控账目内借用一份独占字区，按原方向解释已签发参数。
    /// @pre op 只查询轴 0、1，比较界为实际纳米值的两倍，不留存借用。
    /// @post 工作区在返回前真实归还。失败和取消不会产生近似结果。
    /// @complexity 每个坐标判断至多两次有界根比较，不建立采样表或折线。
    pub(super) fn evaluate<T>(
        self, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
        op: impl FnOnce(&mut Compare<'_>) -> Result<T>,
    ) -> Result<T> {
        self.linear(ledger, cancel, |sign| op(&mut |axis, h| {
            require(axis < 2)?;
            if let Some(result) = outside(h) { return Ok(result); }
            sign(if axis == 0 { [2,0] } else { [0,2] }, h)
        }))
    }

    /// @brief 比较 (P−O)·D 与零，先限制调用方提供的原点和方向向量再进入定宽运算。
    /// @pre O 在 P0 窗内，D 为端点差或其正交旋转。调用内复用一份数值字区。
    /// @post 零向量也有确定的零值。错误、取消及超界不能解释为共线。
    pub(super) fn project<T>(
        self, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
        op: impl FnOnce(&mut Projection<'_>) -> Result<T>,
    ) -> Result<T> {
        self.linear(ledger,cancel,|sign| projections(sign,op))
    }

    /// 圆行程批次的方向、排序和足点分类顺序借用一份已计量缓冲。
    pub(super) fn project_in<T>(
        self, words: &mut [u32], cancel: CancellationToken<'_>,
        op: impl FnOnce(&mut Projection<'_>) -> Result<T>,
    ) -> Result<T> {
        self.linear_in(words,cancel,|sign| projections(sign,op))
    }

    // 仅由已受检的两种入口使用，比较 P·v 与 h，|vᵢ|≤2×10⁹、|h|≤4×10¹⁸。
    fn linear<T>(
        self, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
        op: impl FnOnce(&mut Linear<'_>) -> Result<T>,
    ) -> Result<T> {
        let capacity = match self {
            Self::Line(..) => line::Exact::words()?,
            Self::Circular(..) => arc::Exact::words()?,
        };
        let mut words = BudgetedScratch::try_allocate_filled(ledger, capacity, 0u32, cancel)
            .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
        self.linear_in(words.as_mut_slice(),cancel,op)
    }

    fn linear_in<T>(
        self, words: &mut [u32], cancel: CancellationToken<'_>, op: impl FnOnce(&mut Linear<'_>) -> Result<T>,
    ) -> Result<T> {
        match self {
            Self::Line([a, b], parameter) => {
                let mut exact = line::Exact::new(words, cancel);
                let first = [a.x(), a.y()].map(i128::from);
                let last = [b.x(), b.y()].map(i128::from);
                op(&mut |v, h| {
                    let start = dot(first, v);
                    let m = dot(last, v) - start;
                    let n = h - start;
                    if m == 0 { return Ok(0i128.cmp(&n)); }
                    // 偏移和斜率各不超过 8×10¹⁸，根比较交叉差不超过 1.28×10³⁸。
                    let root = line::Parameter::ratio(n * m.signum(), m.abs());
                    let sign = exact.compare(parameter.0, root)?;
                    Ok(if m < 0 { sign.reverse() } else { sign })
                })
            }
            Self::Circular(source, parameter) => {
                observe_at(cancel, ErrorStage::CandidateValidation)?;
                let (o, chart) = expected_chart(source, parameter.chart)?;
                let mut exact = arc::Exact::new(words, cancel);
                op(&mut |v, h| {
                    let k = dot(o, v) - h;
                    let u = dot(chart.u, v);
                    let form = Form { a: k-u, b: dot(chart.w, v), c: k+u, h: 0, r: 1 };
                    polynomial(form, parameter.root, &mut exact)
                })
            }
        }
    }
}

fn projections<T>(
    sign: &mut Linear<'_>, op: impl FnOnce(&mut Projection<'_>) -> Result<T>,
) -> Result<T> {
    op(&mut |origin, direction| {
        require(origin.iter().all(|v| v.unsigned_abs() <= 1_000_000_000))?;
        require(direction.iter().all(|v| v.unsigned_abs() <= 2_000_000_000))?;
        let vector = direction.map(i128::from);
        sign(vector, dot(origin.map(i128::from), vector))

    })
}

// P0 直段不越出窗口。支撑圆的每轴绝对值至多 (1+√8)×10⁹，严格小于 4×10⁹。
fn outside(h: i128) -> Option<Ordering> {
    if h >= 8_000_000_000 { Some(Less) }
    else if h <= -8_000_000_000 { Some(Greater) }
    else { None }
}

/// F(t)=a t²+2bt+c，a=k−u、c=k+u。|k|、|u|、|b| 各至多 8×10¹⁸。
/// ac=k²−u² 的绝对值至多 6.4×10³⁷，故 b²−ac 的绝对值至多 1.28×10³⁸。
/// 比较器的分支按实值从小到大解释，负首项只影响根内外的符号。
fn polynomial(form: Form, t: Root, exact: &mut arc::Exact<'_, '_>) -> Result<Ordering> {
    let Form { a, b, c, .. } = form;
    let mut compare = |branch| exact.compare(t, Root { form, branch });
    if a == 0 {
        if b == 0 { return Ok(c.cmp(&0)); }
        let side = compare(0)?;
        return Ok(if b < 0 { side.reverse() } else { side });
    }
    let outside = a.cmp(&0);
    let delta = b*b - a*c;
    if delta < 0 { return Ok(outside); }
    let left = compare(-1)?;
    if left == Equal { return Ok(Equal); }
    if left == Less || delta == 0 { return Ok(outside); }
    Ok(match compare(1)? {
        Less => outside.reverse(),
        Equal => Equal,
        Greater => outside,
    })
}

//! 组头在前，稀疏变动在后。只把已经核验的参数编码交给公开读者。

use super::{path::Path, super::ClearanceParameter};
use crate::arc_profile::ArcClearanceParameter;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::arc_profile::{CircleTraversal, Form, Root};
use cosmos_support_checker::DirectedFragment;
use super::result::{ClearanceChange, ClearanceCounts, ClearanceEvent};
use crate::error::capacity_error;
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_region_boundary::segment_profile::{Parameter, Square};

/// 只由本模块切出定宽参数。签发前解出的值只作编码核对。
pub struct Head<'a>(&'a [u64]);

/// 仅供同一签发边界内核对冻结编码，核对之前不能交付解出的参数。
pub(in crate::segment_profile) fn decode<S: Path>(words: &[u64]) -> Option<S::Parameter> {
    S::read(Head(words.get(..S::WIDTH)?))
}

pub(in crate::segment_profile) fn parameter(value: Parameter) -> Result<[u64; 8]> {
    let Square { u, v, r } = value.square;
    let signed = |n| i64::try_from(n).map(|x| x as u64).map_err(|_| capacity_error());
    Ok([
        signed(value.n)?, signed(value.d)?, u as u64, (u >> 64) as u64,
        v as u64, (v >> 64) as u64, signed(r)?, i64::from(value.branch) as u64,
    ])
}

fn read_parameter(head: &[u64]) -> Option<Parameter> {
    let [n, d, lo, hi, a, b, r, branch, ..] = *head else { return None; };
    let join = |lower: u64, upper: u64| (i128::from(upper) << 64) | i128::from(lower);
    let square = Square { u: join(lo, hi), v: join(a, b), r: i128::from(r as i64) };
    Some(Parameter {
        n: i128::from(n as i64), d: i128::from(d as i64),
        branch: i8::try_from(branch as i64).ok()?, square,
    })
}

impl Path for [Point; 2] {
    type Parameter = ClearanceParameter;
    const WIDTH: usize = 8;
    fn read(head: Head<'_>) -> Option<ClearanceParameter> {
        read_parameter(head.0).map(ClearanceParameter)
    }
}

pub(in crate::segment_profile) fn arc_parameter(t: ArcClearanceParameter) -> Result<[u64; 10]> {
    let Form { a, b, c, h, r } = t.root.form;
    let narrow = |n| i64::try_from(n).map(|x| x as u64).map_err(|_| capacity_error());
    // 即使是纯有理的尾参数，未约分的分母也可能超过 i64。
    Ok([
        a as u64, (a >> 64) as u64, b as u64, (b >> 64) as u64, c as u64, (c >> 64) as u64,
        narrow(h)?, narrow(r)?, i64::from(t.root.branch) as u64, u64::from(t.chart),
    ])
}

impl Path for DirectedFragment {
    type Parameter = ArcClearanceParameter;
    const WIDTH: usize = 10;
    fn read(head: Head<'_>) -> Option<ArcClearanceParameter> {
        let [a, x, b, y, c, z, h, r, branch, chart] = *head.0 else { return None; };
        let join = |lo: u64, hi: u64| (i128::from(hi) << 64) | i128::from(lo);
        let form = Form {
            a: join(a, x), b: join(b, y), c: join(c, z),
            h: i128::from(h as i64), r: i128::from(r as i64),
        };
        let root = Root { form, branch: i8::try_from(branch as i64).ok()? };
        Some(ArcClearanceParameter { chart: u8::try_from(chart).ok()?, root })
    }
}

// 整周与普通弧使用同一图号、半角参数和冻结表示。
impl Path for CircleTraversal {
    type Parameter = ArcClearanceParameter;
    const WIDTH: usize = <DirectedFragment as Path>::WIDTH;
    fn read(head: Head<'_>) -> Option<ArcClearanceParameter> {
        <DirectedFragment as Path>::read(head)
    }
}

pub(super) fn change(word: u64) -> Option<ClearanceChange> {
    if word & 0xffff_fff0 != 0 { return None; }
    let decode = |c| match c { 0 => Some(Less), 1 => Some(Equal), 2 => Some(Greater), _ => None };
    Some(ClearanceChange {
        index: (word >> 32) as u32, at: decode(word & 3)?, after: decode((word >> 2) & 3),
    })
}

fn counts(total: u32, word: u64) -> Option<ClearanceCounts> {
    let less = (word >> 32) as u32;
    let equal = word as u32;
    (less.checked_add(equal)? <= total).then_some(ClearanceCounts { total, less, equal })
}

/// 冻结检查和公开视图走同一解码路径。序号、范围和计数先受检；参数须另对照已验代表。
pub(super) fn event<S: Path>(
    words: &[u64], groups: usize, targets: u32, index: usize,
) -> Option<ClearanceEvent<'_, S::Parameter>> {
    if index >= groups { return None; }
    let width = S::WIDTH.checked_add(4)?;
    let head = words.get(index.checked_mul(width)?..)?.get(..width)?;
    let (t, fields) = head.split_at(S::WIDTH);
    let base = groups.checked_mul(width)?;
    let begin = base.checked_add(usize::try_from(fields[0]).ok()?)?;
    let end = begin.checked_add(usize::try_from(fields[1]).ok()?)?;
    let after = if index + 1 < groups {
        Some(counts(targets, fields[3])?)
    } else {
        if fields[3] != 0 { return None; }
        None
    };
    Some(ClearanceEvent {
        parameter: S::read(Head(t))?,
        at: counts(targets, fields[2])?, after, changes: words.get(begin..end)?,
    })
}

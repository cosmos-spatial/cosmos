//! 原片号决定局部参数种类。接头存到达坐标，按原片次序恢复出发坐标。

use super::{RouteKnot, RouteParameter, RoutePiece, RoutePosition};
use crate::arc_profile::ArcClearanceParameter;
use crate::segment_profile::{ClearanceParameter, map::codec};
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{arc_profile::Root, segment_profile::Parameter};
use cosmos_support_checker::DirectedFragment;

pub(super) fn encode(value: RouteParameter) -> Result<[u64; 10]> {
    match value {
        RouteParameter::Line(t) => {
            let mut out = [0; 10];
            out[..8].copy_from_slice(&codec::parameter(t.0)?);
            Ok(out)
        }
        RouteParameter::Circular(t) => codec::arc_parameter(t),
    }
}

pub(super) fn zero(piece: RoutePiece) -> RouteParameter {
    match piece {
        RoutePiece::Line(_) => RouteParameter::Line(ClearanceParameter(Parameter::ratio(0, 1))),
        _ => RouteParameter::Circular(ArcClearanceParameter { chart: 0, root: Root::ratio(0, 1) }),
    }
}

/// 冻结核验与公开视图共用此解码。候选中的原片号、填充和保留位一律受检。
pub(super) fn read(pieces: &[RoutePiece], words: &[u64], index: usize) -> Option<RouteKnot> {
    let row = words.get(index.checked_mul(11)?..)?.get(..11)?;
    let (&tag, t) = row.split_first()?;
    if tag & 0xffff_ffe0 != 0 { return None; }
    let order = |x| match x { 0 => Some(Less), 1 => Some(Equal), 2 => Some(Greater), _ => None };
    let at = order(tag & 3)?;
    let after = order((tag >> 2) & 3);
    let piece = (tag >> 32) as u32;
    let parameter = match pieces.get(piece as usize)? {
        RoutePiece::Line(_) => {
            if t[8..] != [0, 0] { return None; }
            RouteParameter::Line(codec::decode::<[Point; 2]>(t)?)
        }
        _ => RouteParameter::Circular(codec::decode::<DirectedFragment>(t)?),
    };
    let stored = RoutePosition { piece, parameter };
    let (position, incoming) = if tag & 16 != 0 {
        let next = (piece as usize).checked_add(1)?;
        let i = if next == pieces.len() { 0 } else { next };
        let start = RoutePosition { piece: u32::try_from(i).ok()?, parameter: zero(*pieces.get(i)?) };
        (start, Some(stored))
    } else {
        (stored, None)
    };
    Some(RouteKnot { position, incoming, at, after })
}

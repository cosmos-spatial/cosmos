//! 将冻结真段逐片限制，核对两端和整片内部。既不重建标记表，也不依赖相邻片的分类。

use super::{RouteDomain, RoutePiece, visit::View};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::segment_profile::circular_nearest::directions::{Frame, delta};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{ClearanceFootKind, arc_profile::CircularSource, clearance_nearest::decode};

/// 足点类别已经通过原号和距离的独立核验。这里只检查到原片时刻的原像。
fn matches(
    piece: RoutePiece, reference: Point, kind: Option<ClearanceFootKind>, got: [bool; 3],
) -> Result<()> {
    use ClearanceFootKind as K;
    let [start, middle, end] = got;
    let Some(kind) = kind else { return require(!start && !middle && !end); };
    require(match (piece, kind) {
        (RoutePiece::Line([a, b]), K::Point) => a == b && start && middle && end,
        (RoutePiece::Arc(_) | RoutePiece::Circle(_), K::WholeSupport) => start && middle && end,
        (RoutePiece::Arc(_), K::BothEndpoints) => start && !middle && end,
        (RoutePiece::Line(_) | RoutePiece::Arc(_), K::Start) => start && !middle && !end,
        (RoutePiece::Line(_) | RoutePiece::Arc(_), K::End) => !start && !middle && end,
        (RoutePiece::Line(_), K::SegmentInterior) | (RoutePiece::Arc(_), K::Radial) =>
            !start && middle && !end,
        (RoutePiece::Circle(path), K::Radial) => {
            // 非零向量按正向极角落在图 0 的零参数，当且仅当径向足点是出发点。
            let frame = Frame::new(CircularSource::Traversal(path))?;
            let ray = delta([reference.x(), reference.y()], frame.center);
            require(ray != [0, 0])?;
            let t = frame.time(ray);
            let anchor = t.chart == 0 && t.root == cosmos_region_boundary::arc_profile::Root::ratio(0, 1);
            start == end && start == anchor && middle != anchor
        }
        _ => false,
    })
}

/// @brief 对每个原片用同一接头位分别核对两侧包含性，再按公开视图读取全部最近分量。
/// @pre winners 已逐原片核验，严格按原号递增。片数非零且不超过 u32::MAX。
/// @post 检查所有线性段的合法性、覆盖和极大性，周期切口的两个代表须一致。
/// @complexity N 片、W 个获胜片，O(N+W) 时间，常数个只读游标，无申请。
pub(super) fn verify(view: View<'_>, winners: &[u64], cancel: CancellationToken<'_>) -> Result<()> {
    let stage = ErrorStage::CandidateValidation;
    let periodic = view.domain == RouteDomain::Loop;
    let n = view.pieces.len();
    let last = n.checked_mul(2).and_then(|x| x.checked_sub(usize::from(periodic))).ok_or_else(capacity_error)?;
    let words = view.words;
    require(!words.is_empty() && words.len() % 2 == 0)?;
    let mut prior = None;
    for pair in words.chunks_exact(2) {
        observe_at(cancel, stage)?;
        require(pair[0] <= pair[1] && pair[1] <= last as u64)?;
        if let Some(end) = prior { require(pair[0] > end + 1)?; }
        prior = Some(pair[1]);
    }

    let mut runs = words;
    let mut marked = |index: usize| {
        let value = index as u64;
        while !runs.is_empty() && runs[1] < value { runs = &runs[2..]; }
        !runs.is_empty() && runs[0] <= value
    };
    let mut next = winners;
    let mut left = marked(0);
    let initial = left;
    for (i, &piece) in view.pieces.iter().enumerate() {
        observe_at(cancel, stage)?;
        let mid = marked(2 * i + 1);
        let right = if periodic && i + 1 == n { initial } else { marked(2 * i + 2) };
        let mut kind = None;
        if let Some(&word) = next.first() {
            let (id, value) = decode(word).ok_or_else(rejected)?;
            require(id as usize >= i)?;
            if id as usize == i {
                kind = Some(value);
                next = &next[1..];
            }
        }
        matches(piece, view.reference, kind, [left, mid, right])?;
        left = right;
    }
    require(next.is_empty())?;
    for i in 0..view.len() {
        observe_at(cancel, stage)?;
        view.interval(i)?;
    }
    Ok(())
}

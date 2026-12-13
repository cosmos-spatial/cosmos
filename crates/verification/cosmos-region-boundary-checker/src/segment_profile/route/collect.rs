//! 拼接前先按输入次序保存已验的单片分段。接头的两行在核对前不互相覆盖。

use super::{RouteDomain, RouteParameter, RoutePiece, RoutePosition, codec};
use crate::arc_profile;
use crate::clearance_bounds::Source;
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::segment_profile::{ClearanceObstacle, blocks::Rows, entry, map::workspace};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_region_boundary::{arc_profile as arc, route_profile::Input, segment_profile as line};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::DirectedFragment;

/// 从原片直接取无方向的距离支撑。停驻的支撑是点，时间域仍由原片保留。
pub(super) fn support(piece: RoutePiece) -> crate::segment_profile::ClearanceSupport {
    use crate::segment_profile::ClearanceSupport;
    let xy = |p: Point| [p.x(), p.y()];
    match piece {
        RoutePiece::Line([a, b]) if a == b => ClearanceSupport::Point(a),
        RoutePiece::Line([a, b]) => ClearanceSupport::Fragment(DirectedFragment::Segment {
            start: xy(a), end: xy(b),
        }),
        RoutePiece::Arc(arc) => ClearanceSupport::Fragment(arc),
        RoutePiece::Circle(path) => ClearanceSupport::Circle { center: path.center, through: path.start },
    }
}

fn mismatch() -> Error {
    Error { code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: None }
}

impl RoutePiece {
    fn ends(self) -> Result<[[i32; 2]; 2]> {
        match self {
            Self::Line(path) => Ok(path.map(|p| [p.x(), p.y()])),
            Self::Arc(fragment) => {
                arc::CircularSource::Arc(fragment).validate()?;
                let DirectedFragment::Arc { start, end, .. } = fragment else { return Err(mismatch()); };
                Ok([start, end])
            }
            Self::Circle(path) => {
                arc::CircularSource::Traversal(path).validate()?;
                Ok([[path.start.x(), path.start.y()]; 2])
            }
        }
    }
}

/// 先按整纳米端点逐片核对输入，不以目标很远或目标相同跳过接续检查。
pub(super) fn validate(
    pieces: &[RoutePiece], domain: RouteDomain, obstacle: ClearanceObstacle, cancel: CancellationToken<'_>,
) -> Result<()> {
    obstacle.support.validate()?;
    validate_path(pieces, domain, cancel)
}

/// 接续只由原片和路径域决定，距离目标不参与判定。
pub(super) fn validate_path(
    pieces: &[RoutePiece], domain: RouteDomain, cancel: CancellationToken<'_>,
) -> Result<()> {
    let n = u32::try_from(pieces.len()).map_err(|_| capacity_error())?;
    if n == 0 { return Err(mismatch()); }
    let mut first = None;
    let mut previous = None;
    for (i, piece) in pieces.iter().enumerate() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let indexed = |error| Error { input_index: Some(i as u64), ..error };
        let [start, end] = piece.ends().map_err(indexed)?;
        if previous.is_some_and(|p| p != start) { return Err(indexed(mismatch())); }
        first.get_or_insert(start);
        previous = Some(end);
    }
    if domain == RouteDomain::Loop && previous != first {
        return Err(Error { input_index: Some(u64::from(n - 1)), ..mismatch() });
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) struct Original {
    pub position: RoutePosition,
    pub at: Ordering,
    pub after: Option<Ordering>,
}

impl Original {
    pub fn input(self) -> Result<Input> {
        Ok(Input {
            piece: self.position.piece, parameter: codec::encode(self.position.parameter)?,
            at: self.at, after: self.after,
        })
    }
}

fn words() -> Result<usize> {
    Ok(line::Exact::words()?.max(arc::Exact::words()?))
}

/// @brief 每片单独签发，按原序保留两端。局部证据在追加和回读结束前保持有效。
/// @pre 已校验接续和目标。只在同一账目内独占复用两类精确路径所需的最大字区。
/// @post 每片至少有两个参数，只有尾参数没有后继。失败释放全部块和字区。
/// @complexity M 个原始切点，时间 O(M)，暂存 O(M)；不分配整批最坏容量。
pub(super) fn collect<'l>(
    pieces: &[RoutePiece], obstacle: ClearanceObstacle, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<Rows<'l, Original>> {
    let bound = line::MAX_EVENTS.max(arc_profile::MAX_KNOTS);
    let limit = pieces.len().checked_mul(bound).ok_or_else(capacity_error)?;
    let mut rows = Rows::new(ledger, limit);
    let mut owner = None;
    for (i, &piece) in pieces.iter().enumerate() {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        let id = u32::try_from(i).map_err(|_| capacity_error())?;
        with_profile(piece, obstacle, &mut owner, ledger, cancel, &mut rows,
            |rows, knots| append(rows, id, knots, |k| {
                (RouteParameter::Line(k.parameter()), k.at(), k.after())
            }),
            |rows, knots| append(rows, id, knots, |k| {
                (RouteParameter::Circular(k.parameter()), k.at(), k.after())
            }),
        )?;
    }
    Ok(rows)
}

/// @brief 在同一账目内读取一对的全部已验切点，局部参数和证据只在回调内借用。
/// @pre 原片和目标已经校验，独占字区为空或按两类路径需求的较大值取得。
/// @post 两类路径恰调用一个消费者一次。数值或消费失败原样返回，字区由调用方持有。
/// @complexity 每对固定精度和切点上限，回调自行计入所用资源。
pub(super) fn with_profile<'l, S>(
    piece: RoutePiece, obstacle: ClearanceObstacle, owner: &mut Option<BudgetedScratch<'l, u32>>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>, state: &mut S,
    straight: impl FnOnce(&mut S, &[crate::segment_profile::ClearanceKnot]) -> Result<()>,
    curved: impl FnOnce(&mut S, &[arc_profile::ArcClearanceKnot]) -> Result<()>,
) -> Result<()> {
    let circular = match piece {
        RoutePiece::Line(path) => {
            let q = line::Query::from_support(path, obstacle.support, obstacle.threshold_nm)?;
            let profile = if let Some(value) = entry::by_bound(Source::line(path)?, q)? {
                value
            } else {
                let w = workspace(owner, words, ledger, cancel)?;
                let w = w.get_mut(..line::Exact::words()?).ok_or_else(rejected)?;
                entry::checked_profile(q, &mut line::Exact::new(w, cancel), cancel)?
            };
            return straight(state, profile.knots());
        }
        RoutePiece::Arc(fragment) => arc::CircularSource::Arc(fragment),
        RoutePiece::Circle(path) => arc::CircularSource::Traversal(path),
    };
    let q = arc::Query::on_path(circular, obstacle.support, obstacle.threshold_nm)?;
    let bounds = Source::circular(circular)?;
    let profile = if let Some(order) = bounds.classify(q.target(), q.threshold())? {
        arc_profile::constant(q, arc_profile::endpoints(circular)?, order)?
    } else {
        let w = workspace(owner, words, ledger, cancel)?;
        let w = w.get_mut(..arc::Exact::words()?).ok_or_else(rejected)?;
        arc_profile::checked_profile(q, &mut arc::Exact::new(w, cancel), cancel)?
    };
    curved(state, profile.knots())
}

fn append<T>(
    rows: &mut Rows<'_, Original>, piece: u32, knots: &[T],
    read: impl Fn(&T) -> (RouteParameter, Ordering, Option<Ordering>),
) -> Result<()> {
    require((2..=usize::from(u8::MAX)).contains(&knots.len()))?;
    let begin = rows.len();
    for knot in knots {
        let (parameter, at, after) = read(knot);
        rows.append(Original { position: RoutePosition { piece, parameter }, at, after })?;
    }
    for (j, knot) in knots.iter().enumerate() {
        let actual = rows.get(begin.checked_add(j).ok_or_else(capacity_error)?)?;
        let (parameter, at, after) = read(knot);
        super::check::same(actual.position, RoutePosition { piece, parameter })?;
        require(actual.at == at && actual.after == after && after.is_some() == (j + 1 < knots.len()))?;
    }
    Ok(())
}

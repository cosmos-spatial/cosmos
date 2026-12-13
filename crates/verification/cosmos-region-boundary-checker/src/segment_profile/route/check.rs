//! 原行逐一投影到已经冻结的切点。核对的是每片的限制，没有从候选反推输入。

use super::{RouteDomain, RouteKnot, RouteParameter, RoutePiece, RoutePosition, codec, collect::Original};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::segment_profile::blocks::Rows;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};

/// 表达式须原样来自当前单对，不能用其它片上的等值根或另一种参数替换。
pub(super) fn same(a: RoutePosition, b: RoutePosition) -> Result<()> {
    require(a.piece == b.piece && match (a.parameter, b.parameter) {
        (RouteParameter::Line(x), RouteParameter::Line(y)) => x.0 == y.0,
        (RouteParameter::Circular(x), RouteParameter::Circular(y)) =>
            x.chart == y.chart && x.root == y.root,
        _ => false,
    })
}

/// @brief 用开区间的秩定位输出行，接头处的两份原行分别约束同一行。
/// @pre 原表按原片顺序完整保存已核验的局部行，每片首尾不同序且末行无后继。
/// @post 所有输出行均有唯一的主身份，附加身份恰为被粘合的各片末行。
/// @complexity 原始行数 M，O(M) 时间、常数游标，核验过程只读。
pub(super) fn frozen(
    pieces: &[RoutePiece], domain: RouteDomain, rows: &Rows<'_, Original>,
    words: &[u64], count: usize, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(count > 0 && count.checked_mul(11) == Some(words.len()))?;
    project(pieces, domain, rows, count, cancel, |index| codec::read(pieces, words, index),
        |_, event, raw| {
            require(event.at == raw.at)?;
            if raw.after.is_some() { require(event.after == raw.after)?; }
            Ok(())
        })
}

/// 逐片将已核验的局部表投到唯一原图。规则查询与组图冻结共享身份核销，值合同由调用方判断。
pub(super) fn project(
    pieces: &[RoutePiece], domain: RouteDomain, rows: &Rows<'_, Original>, count: usize,
    cancel: CancellationToken<'_>, read: impl Fn(usize) -> Option<RouteKnot>,
    mut compare: impl FnMut(usize, RouteKnot, Original) -> Result<()>,
) -> Result<()> {
    let mut rank = 0usize;
    let mut piece = 0usize;
    let mut first = true;
    let periodic = domain == RouteDomain::Loop;
    for i in 0..rows.len() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        let raw = rows.get(i)?;
        require(raw.position.piece as usize == piece && piece < pieces.len())?;
        let terminal = raw.after.is_none();
        let last = i + 1 == rows.len();
        require(!terminal || !first)?;
        require(!last || terminal)?;
        let k = if periodic && last { 0 } else { rank };
        let event = read(k).ok_or_else(rejected)?;
        if terminal && (!last || periodic) {
            same(event.incoming.ok_or_else(rejected)?, raw.position)?;
        } else {
            same(event.position, raw.position)?;
            require(event.incoming.is_some() == (first && (periodic || piece > 0)))?;
            require(event.after.is_some() == raw.after.is_some())?;
            rank = rank.checked_add(1).ok_or_else(capacity_error)?;
        }
        compare(k, event, raw)?;
        if terminal { piece = piece.checked_add(1).ok_or_else(capacity_error)?; }
        first = terminal;
    }
    require(piece == pieces.len() && rank == count)
}

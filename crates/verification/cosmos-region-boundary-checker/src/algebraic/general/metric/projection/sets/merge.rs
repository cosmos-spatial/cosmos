//! 按实际请求分派两路闭集运算。生成库只得到只读来源和同账工作区。
use super::super::{PublishedAlgebraicProjection as Image, rows::{Source,Span}, super::Arena};
use crate::publication::line_projection::ProjectionSetOperation as Op;
use cosmos_foundation::Result;
use cosmos_region_boundary::line_projection;
use cosmos_runtime::BudgetedScratch;

pub(super) fn collect<'a,'l>(
    inputs: [&'a Image;2], op: Op, w: &mut Arena<'l,'_>,
) -> Result<BudgetedScratch<'l,Span<'a>>> {
    let sources = inputs.map(Source);
    let (ledger,cancel) = (w.ledger,w.cancel);
    match op {
        Op::Union => line_projection::unite(w,sources,ledger,cancel),
        Op::Intersection => line_projection::intersect(w,sources,ledger,cancel),
    }
}

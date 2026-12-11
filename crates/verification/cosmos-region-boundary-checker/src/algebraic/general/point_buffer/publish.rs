use super::draft::Draft;
use crate::{
    error::{observe,rejected,require},
    region_boolean::{prepare_accounted_filled_contours,prepare_accounted_strict_contours},
};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_intersection::{ContourClosure,ContourInput,FillRule};
use cosmos_runtime::{BudgetedScratch,ResourceLedger};

/// @brief 将已检查的有限弧借给现有旧域严格造面或非零绕数填充。
/// @post 追加的端点使用真实有理和二次值。原 P0 点集和生成暂存不进入返回载荷。
pub(super) fn prepare<'l>(
    draft:&Draft<'_>,ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<crate::publication::PreparedRegion<'l>> {
    let count=draft.edges.len();
    let mut inputs=BudgetedScratch::try_allocate(ledger,count)?;
    let mut views=BudgetedScratch::try_allocate(ledger,count)?;
    let mut max_words=0;
    let mut temp=BudgetedScratch::try_allocate(ledger,0)?;
    let mut widths=[1,1];
    for &arc in draft.edges.as_slice() {
        observe(cancel)?;
        let input=draft.view(arc)?;
        let words=input.reborrow_workspace_layout(cancel)?.capacity();
        if words>max_words {
            drop(temp);
            temp=BudgetedScratch::try_allocate_filled(ledger,words,0u32,cancel)?;
            max_words=words;
        }
        let input=input.reborrow(temp.as_mut_slice(),cancel)?;
        let (carrier,ends)=input.component_bits();
        widths[0]=widths[0].max(carrier);
        widths[1]=widths[1].max(ends);
        inputs.push(input)?;
    }
    for input in inputs.as_slice() {
        observe(cancel)?;
        views.push(input.view(temp.as_mut_slice(),cancel)?)?;
    }
    drop(temp);
    let mut ready=BudgetedScratch::try_allocate(ledger,count)?;
    for view in views.as_slice() {
        observe(cancel)?;
        ready.push(view.fragment())?;
    }
    let mut contours=BudgetedScratch::try_allocate(ledger,draft.stops.len())?;
    let mut start=0;
    for &end in draft.stops.as_slice() {
        observe(cancel)?;
        let fragments=ready.as_slice().get(start..end).ok_or_else(rejected)?;
        contours.push(ContourInput {fragments,closure:ContourClosure::Closed})?;
        start=end;
    }
    require(start==count)?;
    let contours=contours.as_slice();
    if draft.collinear {
        prepare_accounted_strict_contours(contours,count,widths,ledger,cancel)
    } else {
        prepare_accounted_filled_contours(contours,count,widths,FillRule::NonZero,ledger,cancel)
    }
}

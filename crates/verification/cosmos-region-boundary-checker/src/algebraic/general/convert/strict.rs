use super::{Coordinate,Evaluator,Fragment,Numbers,Value};
use crate::{error::{observe,rejected,require},region_boolean::prepare_accounted_strict_contours};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_intersection::{ContourClosure,ContourInput,FragmentInputLimbs,QuadraticInputLimbs,RationalInputLimbs};
use cosmos_runtime::{BudgetedScratch,ResourceLedger};

pub(super) fn prepare<'l>(
    numbers:&Numbers<'_>,fragments:&[Fragment],stops:&[usize],ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<crate::publication::PreparedRegion<'l>> {
    let mut workspace = Evaluator::new(ledger,cancel);
    let mut inputs = BudgetedScratch::try_allocate(ledger,fragments.len())?;
    let mut views = BudgetedScratch::try_allocate(ledger,fragments.len())?;
    let mut widths = [1,1];
    let mut work_words = 0;
    for fragment in fragments {
        observe(cancel)?;
        let [a,b,c] = fragment.carrier.values.map(|v| term(numbers,v));
        let [[a0,b0],[a1,b1]] = fragment.ends.map(|p| p.map(|c| coordinate(numbers,c)));
        let input = FragmentInputLimbs {
            coefficients:[a?,b?,c?],
            endpoints:[[a0?,b0?],[a1?,b1?]],
            arc_direction:fragment.carrier.arc,
        };
        let layout = input.reborrow_workspace_layout(cancel)?;
        work_words = work_words.max(layout.capacity());
        let result = input.reborrow(workspace.workspace(layout.capacity())?,cancel)?;
        let (carrier,endpoints) = result.component_bits();
        widths[0] = widths[0].max(carrier);
        widths[1] = widths[1].max(endpoints);
        inputs.push(result)?;
    }
    for input in inputs.as_slice() {
        observe(cancel)?;
        let view = input.view(workspace.workspace(work_words)?,cancel)?;
        views.push(view)?;
    }
    let mut ready = BudgetedScratch::try_allocate(ledger,fragments.len())?;
    for view in views.as_slice() {
        observe(cancel)?;
        ready.push(view.fragment())?;
    }
    let mut contours = BudgetedScratch::try_allocate(ledger,stops.len())?;
    let mut start = 0;
    for &end in stops {
        observe(cancel)?;
        require(start<end)?;
        let fragments = ready.as_slice().get(start..end).ok_or_else(rejected)?;
        contours.push(ContourInput {fragments,closure:ContourClosure::Closed})?;
        start=end;
    }
    require(start==fragments.len())?;
    prepare_accounted_strict_contours(contours.as_slice(),fragments.len(),widths,ledger,cancel)
}

fn term<'a>(n:&'a Numbers<'_>,value:Value) -> Result<RationalInputLimbs<'a>> {
    let value = n.get(value)?;
    require(value.root_count()==0)?;
    value.coefficient(0,0)
}

fn coordinate<'a>(n:&'a Numbers<'_>,value:Coordinate) -> Result<QuadraticInputLimbs<'a>> {
    Ok(QuadraticInputLimbs {
        center:term(n,value.center)?,
        radical:value.radical.map(|(branch,r)| Ok((branch,term(n,r)?))).transpose()?,
    })
}
